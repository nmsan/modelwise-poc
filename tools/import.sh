#!/usr/bin/env bash
# Export talents from the restored production MySQL and load them into the
# search database, building each talent's profile sentence on the way in.
set -euo pipefail

CSV="${1:-/tmp/talents.csv}"
PSQL=(psql -h 127.0.0.1 -p 55432 -U postgres -d modelwise_search -v ON_ERROR_STOP=1)
export PGPASSWORD=modelwise

cd "$(dirname "$0")/.."

echo "Exporting from MySQL..."
mysql -h 127.0.0.1 -u root models --batch --raw --skip-column-names < tools/export.sql \
  | python3 tools/to_csv.py > "$CSV"

echo "Staging..."
"${PSQL[@]}" -q -c "drop table if exists talents_staging" -c "
create table talents_staging (
  id bigint primary key,
  name text, gender text, height double precision, age integer,
  eye_color text, hair_color text, ethnicity text, country text, city text,
  tattoos boolean, piercings boolean,
  chest double precision, waist double precision, hips double precision,
  shoe_size double precision, clothing_size_top text, cup_size text,
  profile_picture text, tag_text text
)"

"${PSQL[@]}" -q -c "\copy talents_staging from '$CSV' with (format csv, null 'NULL')"

echo "Building profiles..."
"${PSQL[@]}" -q -f tools/import.sql

"${PSQL[@]}" -c "select count(*) as talents, count(embedding) as embedded from talents"

echo
echo "Next: cargo run -- search:import   (embeds every talent with Voyage)"
