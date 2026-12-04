-- Load the CSV export into a staging table, then build each talent's profile
-- sentence. The profile is what gets embedded, so it reads as natural language
-- rather than as a column dump.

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
  concat_ws(', ',
    initcap(s.gender),
    case when s.age is not null then s.age || ' years old' end,
    case when s.height is not null then round(s.height) || 'cm tall' end,
    case when s.hair_color is not null then s.hair_color || ' hair' end,
    case when s.eye_color is not null then s.eye_color || ' eyes' end,
    s.ethnicity,
    case when coalesce(s.city, s.country) is not null
         then 'based in ' || concat_ws(', ', s.city, s.country) end,
    case when s.clothing_size_top is not null then 'top size ' || s.clothing_size_top end,
    case when s.cup_size is not null then 'cup size ' || s.cup_size end,
    case when s.shoe_size is not null then 'shoe size ' || round(s.shoe_size) end,
    case when s.chest is not null and s.waist is not null and s.hips is not null
         then 'measurements ' || round(s.chest) || '-' || round(s.waist) || '-' || round(s.hips) end,
    case when s.tattoos then 'has tattoos' else 'no tattoos' end,
    case when s.piercings then 'has piercings' else 'no piercings' end
  ) as profile,
  coalesce(s.tag_text, ''),
  s.gender, s.height, s.age, s.eye_color, s.hair_color, s.ethnicity,
  s.country, s.city, coalesce(s.tattoos, false), coalesce(s.piercings, false),
  s.chest, s.waist, s.hips, s.shoe_size, s.clothing_size_top, s.cup_size, s.profile_picture
from talents_staging s;

drop table talents_staging;

commit;
