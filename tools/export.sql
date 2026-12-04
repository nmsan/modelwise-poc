SELECT JSON_OBJECT(
  'id', m.id,
  'name', NULLIF(TRIM(CONCAT_WS(' ', m.first_name, m.last_name)), ''),
  'gender', LOWER(NULLIF(m.gender, '')),
  'height', m.height,
  'age', TIMESTAMPDIFF(YEAR, m.date_of_birth, CURDATE()),
  'eye_color', LOWER(NULLIF(m.eye_color, '')),
  'hair_color', LOWER(COALESCE(NULLIF(m.hair_color, ''), NULLIF(m.hair_color_other, ''))),
  'ethnicity', LOWER(COALESCE(NULLIF(m.ethnicity, ''), NULLIF(m.ethnicity_other, ''))),
  'country', NULLIF(m.country, ''),
  'city', NULLIF(m.city, ''),
  'tattoos', COALESCE(m.tattoos, 0),
  'piercings', COALESCE(m.piercings, 0),
  'chest', m.chest,
  'waist', m.waist,
  'hips', m.hips,
  'shoe_size', m.shoe_size,
  'clothing_size_top', NULLIF(m.clothing_size_top, ''),
  'cup_size', NULLIF(m.cup_size, ''),
  'profile_picture', m.profile_picture,
  'tag_text', COALESCE((
      SELECT GROUP_CONCAT(JSON_UNQUOTE(JSON_EXTRACT(t.name, '$.en')) ORDER BY t.order_column SEPARATOR ', ')
      FROM taggables tg JOIN tags t ON t.id = tg.tag_id
      WHERE tg.taggable_type = 'model' AND tg.taggable_id = m.id
  ), '')
)
FROM models m
WHERE m.height IS NOT NULL AND m.gender IS NOT NULL;
