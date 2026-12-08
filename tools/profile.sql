-- Build each talent's profile sentence from its recorded fields. The profile is what gets
-- embedded and keyword-searched, so it reads as natural language rather than as a column dump:
-- a stored value that isn't a description ("none", "other") is translated or left out, never
-- printed as-is. "none hair" matches neither "bald" nor "no hair", for keywords or for meaning.
--
-- Run by tools/import.sh after loading, and on its own to rebuild profiles in place. Then re-embed:
-- cargo run -- search:import Talent

update talents set profile = concat_ws(', ',
  initcap(gender),
  case when age is not null then age || ' years old' end,
  case when height is not null then round(height) || 'cm tall' end,
  case
    when hair_color = 'none' then 'bald, shaved head, no hair'
    when hair_color in ('other', '') then null
    when hair_color is not null then hair_color || ' hair'
  end,
  case when eye_color not in ('other', '') then eye_color || ' eyes' end,
  case when ethnicity not in ('other', '') then ethnicity end,
  case when nullif(coalesce(city, country), '') is not null
       then 'based in ' || concat_ws(', ', nullif(city, ''), nullif(country, '')) end,
  case when clothing_size_top is not null then 'top size ' || clothing_size_top end,
  case when cup_size is not null then 'cup size ' || cup_size end,
  case when shoe_size is not null then 'shoe size ' || round(shoe_size) end,
  case when chest is not null and waist is not null and hips is not null
       then 'measurements ' || round(chest) || '-' || round(waist) || '-' || round(hips) end,
  case when tattoos then 'has tattoos' else 'no tattoos' end,
  case when piercings then 'has piercings' else 'no piercings' end
);
