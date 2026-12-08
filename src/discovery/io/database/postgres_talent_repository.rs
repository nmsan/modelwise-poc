use std::collections::HashSet;

use laravel::db::{self, Builder, col};

use crate::discovery::entities::{
    Candidate, Facets, Intent, Preferences, Scope, Talent, TalentProfile, Vocabulary, split_tags,
};
use crate::discovery::use_cases::contracts::TalentRepository;
use crate::discovery::use_cases::{FilterOption, FilterOptions};

const NAME_SIMILARITY_FLOOR: f64 = 0.38;
const EXACT_NAME: f64 = 1.0;
const WHOLE_NAME_WORD: f64 = 0.95;
const NAME_CONTAINS_MID_WORD: f64 = 0.3;

const COLUMNS: [&str; 12] = [
    "id",
    "name",
    "gender",
    "age",
    "height",
    "country",
    "city",
    "hair_color",
    "eye_color",
    "tag_text",
    "profile",
    "profile_picture",
];

macro_rules! talent_row {
    ($name:ident { $($extra:ident : $ty:ty),* $(,)? }) => {
        #[derive(db::FromRow)]
        struct $name {
            id: i64,
            name: String,
            gender: Option<String>,
            age: Option<i32>,
            height: Option<f64>,
            country: Option<String>,
            city: Option<String>,
            hair_color: Option<String>,
            eye_color: Option<String>,
            tag_text: String,
            profile: String,
            profile_picture: Option<String>,
            $($extra: $ty,)*
        }

        impl $name {
            fn talent(self) -> Talent {
                Talent {
                    id: self.id,
                    name: self.name,
                    gender: self.gender,
                    age: self.age,
                    height: self.height,
                    country: self.country,
                    city: self.city,
                    hair_color: self.hair_color,
                    eye_color: self.eye_color,
                    tag_text: self.tag_text,
                    profile: self.profile,
                    profile_picture: self.profile_picture,
                }
            }
        }
    };
}

talent_row!(Row {});
talent_row!(ScoredRow { text_score: Option<f32>, distance: Option<f64>, photo_distance: Option<f64> });
talent_row!(NamedRow { score: Option<f64> });
talent_row!(ProfileRow {
    ethnicity: Option<String>,
    tattoos: bool,
    piercings: bool,
    chest: Option<f64>,
    waist: Option<f64>,
    hips: Option<f64>,
    shoe_size: Option<f64>,
    clothing_size_top: Option<String>,
    cup_size: Option<String>,
});

const PROFILE_COLUMNS: [&str; 9] = [
    "ethnicity",
    "tattoos",
    "piercings",
    "chest",
    "waist",
    "hips",
    "shoe_size",
    "clothing_size_top",
    "cup_size",
];

impl ProfileRow {
    fn profile(mut self) -> TalentProfile {
        let ethnicity = self.ethnicity.take();
        let clothing_size_top = self.clothing_size_top.take();
        let cup_size = self.cup_size.take();
        let (tattoos, piercings) = (self.tattoos, self.piercings);
        let (chest, waist, hips, shoe_size) = (self.chest, self.waist, self.hips, self.shoe_size);
        let talent = self.talent();

        TalentProfile {
            tags: split_tags(&talent.tag_text),
            talent,
            ethnicity,
            tattoos,
            piercings,
            chest,
            waist,
            hips,
            shoe_size,
            clothing_size_top,
            cup_size,
        }
    }
}

#[derive(Clone, Copy)]
pub struct PostgresTalentRepository;

impl PostgresTalentRepository {
    fn constrained(intent: &Intent, facets: &Facets) -> Builder {
        let mut query = db::table("talents");

        if facets.genders.is_empty() {
            if let Some(gender) = intent.gender.as_deref() {
                query = query.filter(col("gender").eq(gender));
            }
        } else {
            query = query.filter(col("gender").is_in(facets.genders.clone()));
        }

        if facets.ages.is_empty() {
            if let Some(min) = intent.age_min {
                query = query.filter(col("age").ge(min));
            }
            if let Some(max) = intent.age_max {
                query = query.filter(col("age").le(max));
            }
        } else {
            let bands: Vec<db::Condition> = facets
                .ages
                .iter()
                .map(|band| col("age").ge(band.from) & col("age").le(band.to))
                .collect();

            query = query.filter(db::any(bands));
        }

        if let Some(min) = intent.height_min {
            query = query.filter(col("height").ge(min));
        }
        if let Some(max) = intent.height_max {
            query = query.filter(col("height").le(max));
        }

        if let Some(country) = facets.country.as_deref().or(intent.country.as_deref()) {
            // `like` without wildcards: the exact name, in any case ("netherlands", "Netherlands").
            query = query.filter(col("country").like(country));
        }

        if let Some(hair) = facets
            .hair_color
            .as_deref()
            .or(intent.hair_color.as_deref())
        {
            query = query.filter(col("hair_color").contains(hair));
        }

        if let Some(eyes) = intent.eye_color.as_deref() {
            query = query.filter(col("eye_color").contains(eyes));
        }

        if let Some(ethnicity) = intent.ethnicity.as_deref() {
            query = query.filter(col("ethnicity").contains(ethnicity));
        }

        if let Some(tattoos) = intent.tattoos {
            query = query.filter(col("tattoos").eq(tattoos));
        }

        if facets.scope == Scope::WithPhoto {
            query = query.filter(col("profile_picture").is_not_null());
        }

        if let Some(only) = &facets.only {
            query = query.filter(col("id").is_in(only.clone()));
        }

        if !facets.except.is_empty() {
            query = query.filter(col("id").is_not_in(facets.except.clone()));
        }

        if facets.analyzed_only {
            query = query.filter(db::raw!(
                "id IN (SELECT talent_id FROM talent_sources WHERE analyzed_at IS NOT NULL)"
            ));
        }

        query
    }
}

impl TalentRepository for PostgresTalentRepository {
    async fn count(&self) -> laravel::Result<u64> {
        db::table("talents").count().await
    }

    async fn count_matching(&self, intent: &Intent, facets: &Facets) -> laravel::Result<u64> {
        Self::constrained(intent, facets)
            .filter(col("embedding").is_not_null())
            .count()
            .await
    }

    async fn candidates(
        &self,
        intent: &Intent,
        facets: &Facets,
        terms: &str,
        embedding: &[f32],
        photo_embedding: Option<&[f32]>,
        trait_holders: &[i64],
        limit: u64,
    ) -> laravel::Result<Vec<Candidate>> {
        // An empty keyword query (the parser found no word worth matching literally) skips the
        // keyword branch rather than matching everyone on filler words.
        let has_keywords = !terms.trim().is_empty();
        let text = db::search(["profile", "tag_text"], terms).websearch();
        let text_score = || {
            if has_keywords {
                text.clone().relevance().alias("text_score")
            } else {
                db::raw!("NULL::real").alias("text_score")
            }
        };
        let vector = embedding.to_vec();
        let photo = photo_embedding.map(<[f32]>::to_vec);

        let photo_distance = || match &photo {
            Some(photo) => col("photo_embedding")
                .cosine_distance(photo)
                .alias("photo_distance"),
            None => db::raw!("NULL::double precision").alias("photo_distance"),
        };

        let scored = || {
            Self::constrained(intent, facets)
                .select(COLUMNS)
                .add_select([
                    text_score(),
                    col("embedding").cosine_distance(&vector).alias("distance"),
                    photo_distance(),
                ])
                .filter(col("embedding").is_not_null())
        };

        let nearest: Vec<ScoredRow> = scored()
            .order_by(col("embedding").cosine_distance(&vector))
            .limit(limit)
            .get()
            .await?;

        let worded: Vec<ScoredRow> = if has_keywords {
            scored()
                .filter(text.clone())
                .order_by(text.clone())
                .limit(limit / 2)
                .get()
                .await?
        } else {
            vec![]
        };

        // The preference branch: talents whose record meets a soft preference, such as hair colour
        // "none" for "bald". Few talents carry such a value, so without this branch they can sit
        // below the nearest 240 and never reach the pool that gets boosted.
        let preferred: Vec<ScoredRow> = match preferred(&intent.prefer) {
            Some(condition) => {
                scored()
                    .filter(condition)
                    .order_by(col("embedding").cosine_distance(&vector))
                    .limit(limit / 2)
                    .get()
                    .await?
            }
            None => vec![],
        };

        // The photo branch: talents whose photo looks like the brief, whatever their profile says.
        // Without it, a photo match whose text is far from the query never reaches the pool.
        let pictured: Vec<ScoredRow> = match &photo {
            Some(photo) => {
                scored()
                    .filter(col("photo_embedding").is_not_null())
                    .order_by(col("photo_embedding").cosine_distance(photo))
                    .limit(limit / 2)
                    .get()
                    .await?
            }
            None => vec![],
        };

        // The trait branch: talents holding what the request asks for, whatever their text and
        // photo vectors say. Without it, "small nose" can't reach a talent whose embeddings are
        // far from the phrase.
        let holding: Vec<ScoredRow> = if trait_holders.is_empty() {
            vec![]
        } else {
            scored()
                .filter(col("id").is_in(trait_holders.to_vec()))
                .limit(limit / 2)
                .get()
                .await?
        };

        let mut seen = HashSet::new();

        Ok(nearest
            .into_iter()
            .chain(worded)
            .chain(pictured)
            .chain(preferred)
            .chain(holding)
            .filter(|row| seen.insert(row.id))
            .map(|row| {
                let text_score = f64::from(row.text_score.unwrap_or(0.0));
                let distance = row.distance.unwrap_or(1.0);
                let photo_distance = row.photo_distance;

                Candidate {
                    talent: row.talent(),
                    text_score,
                    distance,
                    photo_distance,
                }
            })
            .collect())
    }

    async fn unranked(
        &self,
        intent: &Intent,
        facets: &Facets,
        limit: u64,
    ) -> laravel::Result<Vec<Candidate>> {
        let rows: Vec<Row> = Self::constrained(intent, facets)
            .select(COLUMNS)
            .order_by("id")
            .limit(limit)
            .get()
            .await?;

        Ok(rows
            .into_iter()
            .map(|row| Candidate {
                talent: row.talent(),
                text_score: 0.0,
                distance: 1.0,
                photo_distance: None,
            })
            .collect())
    }

    async fn by_name(&self, needle: &str, limit: u64) -> laravel::Result<Vec<(Talent, f64)>> {
        let escaped = needle
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let contains = format!("%{escaped}%");
        let whole_word = format!("\\m{}\\M", regex_escape(needle));

        let score = db::raw!(
            "CASE WHEN lower(name) = {needle} THEN {EXACT_NAME} \
                  WHEN lower(name) ~ {whole_word} THEN {WHOLE_NAME_WORD} \
                  WHEN lower(name) LIKE {contains} THEN {NAME_CONTAINS_MID_WORD} \
                  ELSE similarity(lower(name), {needle}) END"
        );

        let rows: Vec<NamedRow> = db::table("talents")
            .select(COLUMNS)
            .add_select([score.alias("score")])
            .filter(db::raw!(
                "(lower(name) LIKE {contains} \
                  OR similarity(lower(name), {needle}) > {NAME_SIMILARITY_FLOOR})"
            ))
            .order_by(db::raw!("score").desc())
            .order_by("name")
            .limit(limit)
            .get()
            .await?;

        Ok(rows
            .into_iter()
            .map(|row| {
                let score = row.score.unwrap_or(0.0);
                (row.talent(), score)
            })
            .collect())
    }

    async fn by_id(&self, id: i64) -> laravel::Result<Option<Talent>> {
        let rows: Vec<Row> = db::table("talents")
            .select(COLUMNS)
            .filter(col("id").eq(id))
            .limit(1)
            .get()
            .await?;

        Ok(rows.into_iter().next().map(Row::talent))
    }

    async fn profile(&self, id: i64) -> laravel::Result<Option<TalentProfile>> {
        let rows: Vec<ProfileRow> = db::table("talents")
            .select(COLUMNS)
            .add_select(PROFILE_COLUMNS)
            .filter(col("id").eq(id))
            .limit(1)
            .get()
            .await?;

        Ok(rows.into_iter().next().map(ProfileRow::profile))
    }

    async fn vocabulary(&self) -> laravel::Result<Vocabulary> {
        Ok(Vocabulary {
            hair_colors: values("hair_color", 40).await?,
            eye_colors: values("eye_color", 40).await?,
            ethnicities: values("ethnicity", 40).await?,
            traits: Default::default(),
        })
    }

    async fn filter_options(&self) -> laravel::Result<FilterOptions> {
        Ok(FilterOptions {
            countries: options("country", 25).await?,
            hair_colours: options("hair_color", 16).await?,
        })
    }
}

async fn options(column: &str, limit: u64) -> laravel::Result<Vec<FilterOption>> {
    #[derive(db::FromRow)]
    struct OptionRow {
        value: String,
        count: i64,
    }

    let rows: Vec<OptionRow> = db::table("talents")
        .select((col(column).alias("value"), col("id").count().alias("count")))
        .filter(col(column).is_not_null())
        .group_by([column])
        .order_by(col("id").count().desc())
        .limit(limit)
        .get()
        .await?;

    Ok(rows
        .into_iter()
        .map(|row| FilterOption {
            value: row.value,
            count: row.count,
        })
        .collect())
}

fn preferred(prefer: &Preferences) -> Option<db::Condition> {
    let conditions: Vec<db::Condition> = [
        ("hair_color", prefer.hair_color.as_deref()),
        ("eye_color", prefer.eye_color.as_deref()),
    ]
    .into_iter()
    .filter_map(|(column, wanted)| wanted.map(|value| col(column).contains(value)))
    .collect();

    (!conditions.is_empty()).then(|| db::any(conditions))
}

async fn values(column: &str, limit: u64) -> laravel::Result<Vec<String>> {
    Ok(options(column, limit)
        .await?
        .into_iter()
        .map(|option| option.value)
        .filter(|value| !value.trim().is_empty())
        .collect())
}

fn regex_escape(value: &str) -> String {
    value
        .chars()
        .flat_map(|c| {
            if "\\.^$|()[]{}*+?".contains(c) {
                vec!['\\', c]
            } else {
                vec![c]
            }
        })
        .collect()
}
