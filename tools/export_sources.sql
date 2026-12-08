-- Each talent's onboarding, grouped by onboarding step, for the trait analyzers.
--
-- Contact details (names, email, phone, WhatsApp, parents' names) and social handles are left
-- out: the analyzers never need them, so they never leave the platform. Socials only say which
-- channels the talent has. Internal tags are admin notes, not onboarding, and are left out too.
SELECT JSON_OBJECT(
  'id', m.id,
  'personal', JSON_OBJECT(
    'gender', LOWER(NULLIF(m.gender, '')),
    'age', TIMESTAMPDIFF(YEAR, m.date_of_birth, CURDATE()),
    'city', NULLIF(m.city, ''),
    'country', NULLIF(m.country, '')
  ),
  'characteristics', JSON_OBJECT(
    'hair_color', NULLIF(m.hair_color, ''),
    'hair_color_other', NULLIF(m.hair_color_other, ''),
    'eye_color', NULLIF(m.eye_color, ''),
    'ethnicity', NULLIF(m.ethnicity, ''),
    'ethnicity_other', NULLIF(m.ethnicity_other, ''),
    'height', m.height,
    'chest', m.chest,
    'waist', m.waist,
    'hips', m.hips,
    'inside_leg', m.inside_leg,
    'shoe_size', m.shoe_size,
    'clothing_size_top', NULLIF(m.clothing_size_top, ''),
    'cup_size', NULLIF(m.cup_size, ''),
    'tattoos', m.tattoos,
    'piercings', m.piercings,
    'looks', (SELECT JSON_ARRAYAGG(JSON_UNQUOTE(JSON_EXTRACT(t.name, '$.en')))
              FROM taggables tg JOIN tags t ON t.id = tg.tag_id
              WHERE tg.taggable_type = 'model' AND tg.taggable_id = m.id AND t.type = 'Looks')
  ),
  'skills', (SELECT JSON_ARRAYAGG(JSON_UNQUOTE(JSON_EXTRACT(t.name, '$.en')))
             FROM taggables tg JOIN tags t ON t.id = tg.tag_id
             WHERE tg.taggable_type = 'model' AND tg.taggable_id = m.id AND t.type = 'Skills'),
  'socials', JSON_OBJECT(
    'instagram', NULLIF(m.instagram, '') IS NOT NULL,
    'tiktok', NULLIF(m.tiktok, '') IS NOT NULL,
    'website', NULLIF(m.website, '') IS NOT NULL,
    'showreel', NULLIF(m.showreel_link, '') IS NOT NULL
  ),
  'exclusive_countries', (SELECT JSON_ARRAYAGG(e.country)
                          FROM model_exclusive_countries e WHERE e.model_id = m.id),
  'professional', JSON_OBJECT(
    'experience', (SELECT JSON_ARRAYAGG(JSON_UNQUOTE(JSON_EXTRACT(t.name, '$.en')))
                   FROM taggables tg JOIN tags t ON t.id = tg.tag_id
                   WHERE tg.taggable_type = 'model' AND tg.taggable_id = m.id
                     AND t.type = 'Modeling experience'),
    'professions', (SELECT JSON_ARRAYAGG(JSON_UNQUOTE(JSON_EXTRACT(t.name, '$.en')))
                    FROM taggables tg JOIN tags t ON t.id = tg.tag_id
                    WHERE tg.taggable_type = 'model' AND tg.taggable_id = m.id
                      AND t.type = 'Professions'),
    'other_categories', NULLIF(TRIM(m.other_categories), '')
  ),
  'photos', JSON_OBJECT(
    'profile', m.profile_picture,
    'portfolio', (SELECT JSON_ARRAYAGG(p.path) FROM (
                    SELECT path FROM photos
                    WHERE photoable_type = 'model' AND photoable_id = m.id
                      AND folder = 'Work experience' AND deleted_at IS NULL
                    ORDER BY sortable_order LIMIT 6) p),
    'activities', (SELECT JSON_ARRAYAGG(p.path) FROM (
                     SELECT path FROM photos
                     WHERE photoable_type = 'model' AND photoable_id = m.id
                       AND folder = 'Activities' AND deleted_at IS NULL
                     ORDER BY sortable_order LIMIT 3) p),
    'tattoos', (SELECT JSON_ARRAYAGG(p.path) FROM (
                  SELECT path FROM photos
                  WHERE photoable_type = 'model' AND photoable_id = m.id
                    AND folder = 'Tattoos' AND deleted_at IS NULL
                  ORDER BY sortable_order LIMIT 2) p),
    'piercings', (SELECT JSON_ARRAYAGG(p.path) FROM (
                    SELECT path FROM photos
                    WHERE photoable_type = 'model' AND photoable_id = m.id
                      AND folder = 'Piercings' AND deleted_at IS NULL
                    ORDER BY sortable_order LIMIT 1) p)
  )
)
FROM models m
WHERE m.height IS NOT NULL AND m.gender IS NOT NULL;
