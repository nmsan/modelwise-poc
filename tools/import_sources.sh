#!/usr/bin/env bash
# Load each talent's onboarding sections from the restored production MySQL into
# talent_sources, for `traits:analyze`. Runs the clients inside the database containers, so
# neither mysql nor psql is needed on the host.
#
#   MYSQL_CONTAINER   default modelwise-mysql     (the restored V1 dump, database `models`)
#   PG_CONTAINER      default modelwise-pgvector  (the search database)
set -euo pipefail

MYSQL_CONTAINER="${MYSQL_CONTAINER:-modelwise-mysql}"
PG_CONTAINER="${PG_CONTAINER:-modelwise-pgvector}"
MYSQL_PWD="${MYSQL_PWD:-modelwise}"

cd "$(dirname "$0")/.."

echo "Exporting onboarding sections from MySQL..."
docker exec -i -e MYSQL_PWD="$MYSQL_PWD" "$MYSQL_CONTAINER" \
  mysql -uroot models --default-character-set=utf8mb4 --batch --raw --skip-column-names < tools/export_sources.sql \
  | python3 -c '
import csv, json, sys
w = csv.writer(sys.stdout)
for line in sys.stdin:
    line = line.strip()
    if line.startswith("{"):
        row = json.loads(line)
        w.writerow([row.pop("id"), json.dumps(row, ensure_ascii=False)])
' \
  | docker exec -i "$PG_CONTAINER" sh -c 'cat > /tmp/talent_sources.csv'

echo "Loading into talent_sources..."
docker exec "$PG_CONTAINER" psql -U postgres -d modelwise_search -v ON_ERROR_STOP=1 -q \
  -c "create temp table sources_staging (talent_id bigint, sections jsonb)" \
  -c "\copy sources_staging from '/tmp/talent_sources.csv' with (format csv)" \
  -c "insert into talent_sources (talent_id, sections)
      select s.talent_id, s.sections from sources_staging s join talents t on t.id = s.talent_id
      on conflict (talent_id) do update set sections = excluded.sections"

docker exec "$PG_CONTAINER" psql -U postgres -d modelwise_search -c \
  "select count(*) as sources, count(analyzed_at) as analyzed from talent_sources"
