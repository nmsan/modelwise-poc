-- Load the CSV export into a staging table, then build each talent's profile
-- sentence with profile.sql. The profile is what gets embedded, so it reads as
-- natural language rather than as a column dump.

-- Run through tools/import.sh, which creates talents_staging and fills it first.

begin;

truncate table talents;

insert into talents (
  id, name, profile, tag_text, gender, height, age, eye_color, hair_color, ethnicity,
  country, city, tattoos, piercings, chest, waist, hips, shoe_size,
  clothing_size_top, cup_size, profile_picture
)
select
  s.id,
  s.name,
  '' as profile,  -- built by profile.sql below, from the loaded columns
  coalesce(s.tag_text, ''),
  s.gender, s.height, s.age, s.eye_color, s.hair_color, s.ethnicity,
  s.country, s.city, coalesce(s.tattoos, false), coalesce(s.piercings, false),
  s.chest, s.waist, s.hips, s.shoe_size, s.clothing_size_top, s.cup_size, s.profile_picture
from talents_staging s;

drop table talents_staging;

\ir profile.sql

commit;
