"""Convert the MySQL JSON-per-line export into CSV for Postgres \\copy."""
import csv, json, sys

COLUMNS = [
    "id", "name", "gender", "height", "age", "eye_color", "hair_color", "ethnicity",
    "country", "city", "tattoos", "piercings", "chest", "waist", "hips", "shoe_size",
    "clothing_size_top", "cup_size", "profile_picture", "tag_text",
]
FLOATS = {"height", "chest", "waist", "hips", "shoe_size"}
BOOLS = {"tattoos", "piercings"}

writer = csv.writer(sys.stdout)
kept = 0

for line in sys.stdin:
    line = line.strip()
    if not line or not line.startswith("{"):
        continue
    row = json.loads(line)
    if not row.get("name"):
        continue

    out = []
    for column in COLUMNS:
        value = row.get(column)
        if value is None or value == "":
            # tag_text is NOT NULL on the talents table, so an empty string stays empty.
            out.append("" if column == "tag_text" else "NULL")
        elif column in FLOATS:
            out.append(float(value))
        elif column in BOOLS:
            out.append("true" if int(value) else "false")
        else:
            out.append(value)
    writer.writerow(out)
    kept += 1

print(f"rows: {kept}", file=sys.stderr)
