use laravel::axum::response::Html;
use laravel::prelude::*;
use laravel::routing::Router;
use serde::Serialize;

use crate::discovery::entities::{
    AgeBand, BriefRole, Facets, Intent, NameMatch, ResolvedRequirement, Scope, ScoredTalent, TalentProfile,
    Weights,
};
use crate::discovery::io::ai::{
    LanguageModelBriefReader, LanguageModelQueryParser, LanguageModelTraitExtractor, VoyageEmbedder, VoyagePhotoEmbedder,
};
use crate::discovery::io::database::{PostgresTalentRepository, PostgresTraitRepository};
use crate::discovery::use_cases::contracts::TalentRepository;
use crate::discovery::use_cases::{
    BRIEF_MAX_CHARS, FilterOptions, FindTalentByNameAction, GetFilterOptionsAction,
    GetTalentProfileAction, SearchTalentsAction, SearchTalentsCommand, SplitBriefAction,
};

fn search_talents() -> SearchTalentsAction<
    PostgresTalentRepository,
    VoyageEmbedder,
    VoyagePhotoEmbedder,
    LanguageModelQueryParser,
    PostgresTraitRepository,
    LanguageModelTraitExtractor,
> {
    SearchTalentsAction::new(
        PostgresTalentRepository,
        VoyageEmbedder,
        VoyagePhotoEmbedder,
        LanguageModelQueryParser,
    )
    .with_traits(PostgresTraitRepository)
    .with_photo_reader(LanguageModelTraitExtractor)
}

fn find_by_name() -> FindTalentByNameAction<PostgresTalentRepository> {
    FindTalentByNameAction::new(PostgresTalentRepository)
}

pub fn routes(route: &mut Router) {
    route.get("/", page);
    route.get("/search", search_handler);
    // Reading a photo takes two model calls; allow well over the 30-second default.
    route
        .post("/search/photo", photo_search_handler)
        .middleware(laravel::http::middleware::Timeout::after(2.minutes()));
    // One call to split the brief, then every role searched at once.
    route
        .post("/search/brief", brief_search_handler)
        .middleware(laravel::http::middleware::Timeout::after(3.minutes()));
    route.get("/facets", facets_handler);
    route.get("/talents/{talent}", profile_handler);
    route.get("/talents/{talent}/photos", photos_handler);
}

#[laravel::query]
pub struct SearchInput {
    #[default]
    pub q: String,

    pub gender: Option<String>,
    pub age: Option<String>,
    pub country: Option<String>,
    pub hair: Option<String>,
    pub scope: Option<String>,

    pub text_weight: Option<f64>,
    pub semantic_weight: Option<f64>,
    pub photo_weight: Option<f64>,
    /// `0` turns trait ranking off, for comparing with and without it.
    pub trait_weight: Option<f64>,
    /// `1` searches only talents whose onboarding has been analyzed into traits.
    pub analyzed: Option<String>,
}

#[derive(Serialize)]
pub struct Constraint {
    label: String,
    source: &'static str,
}

#[derive(Serialize)]
pub struct Suggestion {
    label: String,
    apply: serde_json::Value,
}

#[derive(Serialize)]
pub struct Results {
    intent: Intent,
    applied: Vec<Constraint>,
    total: u64,
    eligible: u64,
    count: usize,
    talents: Vec<ScoredTalent>,
    requirements: Vec<ResolvedRequirement>,
    /// Required looks no analyzed talent has.
    unknown_looks: Vec<String>,
    /// What a reference photo was read as.
    pictured: Vec<String>,
    suggestions: Vec<Suggestion>,
    name_matches: Vec<NameMatch>,
    name_query: bool,
    unknown_name: bool,
    filters_bypassed: bool,
}

fn parse_list(value: &Option<String>) -> Vec<String> {
    value
        .as_deref()
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_lowercase)
                .collect()
        })
        .unwrap_or_default()
}

fn parse_ages(value: &Option<String>) -> Vec<AgeBand> {
    parse_list(value)
        .iter()
        .filter_map(|band| AgeBand::parse(band))
        .collect()
}

async fn search_handler(Query(input): Query<SearchInput>) -> laravel::Result<Json<Results>> {
    search(input, None).await
}

/// A reference photo, posted as a data URL. The page shrinks it first, so it stays well under
/// the body limit.
#[laravel::input]
pub struct PhotoSearch {
    pub photo: String,
}

/// Larger than any shrunk upload; a bigger body is a mistake, not a photo.
const PHOTO_MAX_BYTES: usize = 1_800_000;

async fn photo_search_handler(
    Query(input): Query<SearchInput>,
    Json(body): Json<PhotoSearch>,
) -> laravel::Result<Json<Results>> {
    let photo = body.photo.trim().to_string();

    if !photo.starts_with("data:image/") || !photo.contains(";base64,") {
        return Err(laravel::abort_with(
            laravel::http::StatusCode::UNPROCESSABLE_ENTITY,
            "The photo must be an image, sent as a base64 data URL.",
        ));
    }

    if photo.len() > PHOTO_MAX_BYTES {
        return Err(laravel::abort_with(
            laravel::http::StatusCode::PAYLOAD_TOO_LARGE,
            "The photo is too large. Send it at most 1600 pixels on the long side.",
        ));
    }

    search(input, Some(photo)).await
}

/// A whole casting brief, pasted as text.
#[laravel::input]
pub struct BriefSearch {
    pub brief: String,
}

#[derive(Serialize)]
pub struct RoleResults {
    role: BriefRole,
    results: Option<Results>,
    /// Why this role's search failed, when it did; the other roles still show.
    error: Option<String>,
}

#[derive(Serialize)]
pub struct BriefResults {
    roles: Vec<RoleResults>,
}

async fn brief_search_handler(
    Query(input): Query<SearchInput>,
    Json(body): Json<BriefSearch>,
) -> laravel::Result<Json<BriefResults>> {
    if body.brief.chars().count() > BRIEF_MAX_CHARS {
        return Err(laravel::abort_with(
            laravel::http::StatusCode::PAYLOAD_TOO_LARGE,
            "The brief is too long. Paste one casting email at a time.",
        ));
    }

    let roles = SplitBriefAction::new(LanguageModelBriefReader)
        .execute(&body.brief)
        .await?;

    let searches = roles
        .iter()
        .map(|role| search(role_input(&input, &role.search), None));
    let found = futures_util::future::join_all(searches).await;

    Ok(Json(BriefResults {
        roles: roles
            .into_iter()
            .zip(found)
            .map(|(role, result)| match result {
                Ok(Json(results)) => RoleResults { role, results: Some(results), error: None },
                Err(error) => {
                    tracing::warn!(%error, role = %role.title, "brief role search failed");
                    RoleResults { role, results: None, error: Some(error.to_string()) }
                }
            })
            .collect(),
    }))
}

/// One role's search. The sidebar's gender, age, country and hair filters are left out: the
/// roles of one brief differ in exactly those, and each role states its own.
fn role_input(input: &SearchInput, phrase: &str) -> SearchInput {
    SearchInput {
        q: phrase.to_string(),
        gender: None,
        age: None,
        country: None,
        hair: None,
        scope: input.scope.clone(),
        text_weight: input.text_weight,
        semantic_weight: input.semantic_weight,
        photo_weight: input.photo_weight,
        trait_weight: input.trait_weight,
        analyzed: input.analyzed.clone(),
    }
}

async fn search(input: SearchInput, photo: Option<String>) -> laravel::Result<Json<Results>> {
    let phrase = input.q.trim().to_string();
    let photo_given = photo.is_some();

    let facets = Facets {
        genders: parse_list(&input.gender),
        ages: parse_ages(&input.age),
        country: input.country.clone().filter(|c| !c.is_empty()),
        hair_color: input.hair.clone().filter(|h| !h.is_empty()),
        scope: match input.scope.as_deref() {
            Some("photos") => Scope::WithPhoto,
            _ => Scope::Everyone,
        },
        analyzed_only: matches!(input.analyzed.as_deref(), Some("1" | "true" | "yes")),
        ..Facets::default()
    };

    let found = find_by_name().execute(&phrase).await?;

    // A phrase beside a photo describes the look; it is never a name to look up.
    if found.is_name_query && photo.is_none() {
        let total = PostgresTalentRepository.count().await?;
        let filters_set = facets.active_count() > 0;

        return Ok(Json(Results {
            intent: Intent {
                terms: phrase,
                ..Intent::default()
            },
            applied: vec![],
            total,
            eligible: total,
            count: 0,
            talents: vec![],
            requirements: vec![],
            unknown_looks: vec![],
            pictured: vec![],
            suggestions: vec![],
            filters_bypassed: filters_set,
            name_query: true,
            unknown_name: false,
            name_matches: found.matches,
        }));
    }

    let outcome = search_talents()
        .execute(SearchTalentsCommand {
            phrase: phrase.clone(),
            facets: facets.clone(),
            weights: Weights {
                text: input.text_weight.unwrap_or(Weights::default().text),
                semantic: input.semantic_weight.unwrap_or(Weights::default().semantic),
                photo: input.photo_weight.unwrap_or(Weights::default().photo),
                traits: input.trait_weight.unwrap_or(Weights::default().traits),
                ..Weights::default()
            },
            limit: 24,
            photo,
        })
        .await?;

    let intent = outcome.intent;

    Ok(Json(Results {
        applied: applied(&intent, &facets),
        suggestions: suggestions(&phrase, &intent, &facets, outcome.talents.is_empty()),
        total: outcome.total,
        eligible: outcome.eligible,
        count: outcome.talents.len(),
        talents: outcome.talents,
        requirements: outcome.requirements,
        unknown_looks: outcome.unknown_looks,
        pictured: outcome.pictured,
        // Words typed beside a photo describe the look; they were never a name.
        unknown_name: found.unknown_name && !photo_given,
        name_matches: found.matches,
        name_query: false,
        filters_bypassed: false,
        intent,
    }))
}

fn applied(intent: &Intent, facets: &Facets) -> Vec<Constraint> {
    let mut applied = Vec::new();

    if !facets.genders.is_empty() {
        applied.push(Constraint {
            label: facets.genders.join(" or "),
            source: "gender",
        });
    } else if let Some(gender) = intent.gender.as_deref() {
        applied.push(Constraint {
            label: gender.to_string(),
            source: "phrase",
        });
    }

    if !facets.ages.is_empty() {
        let labels: Vec<String> = facets.ages.iter().map(AgeBand::label).collect();
        applied.push(Constraint {
            label: format!("age {}", labels.join(", ")),
            source: "age",
        });
    } else {
        if let Some(min) = intent.age_min {
            applied.push(Constraint {
                label: format!("age from {min}"),
                source: "phrase",
            });
        }
        if let Some(max) = intent.age_max {
            applied.push(Constraint {
                label: format!("age to {max}"),
                source: "phrase",
            });
        }
    }

    if let Some(min) = intent.height_min {
        applied.push(Constraint {
            label: format!("height from {min:.0}cm"),
            source: "phrase",
        });
    }
    if let Some(max) = intent.height_max {
        applied.push(Constraint {
            label: format!("height to {max:.0}cm"),
            source: "phrase",
        });
    }

    if let Some(country) = facets.country.as_deref().or(intent.country.as_deref()) {
        applied.push(Constraint {
            label: country.to_string(),
            source: "country",
        });
    }

    if let Some(hair) = facets.hair_color.as_deref() {
        applied.push(Constraint {
            label: format!("{hair} hair"),
            source: "hair",
        });
    }

    if let Some(tattoos) = intent.tattoos {
        let label = if tattoos { "has tattoos" } else { "no tattoos" };
        applied.push(Constraint {
            label: label.to_string(),
            source: "phrase",
        });
    }

    if facets.scope == Scope::WithPhoto {
        applied.push(Constraint {
            label: "has a photo".into(),
            source: "scope",
        });
    }

    applied
}

fn suggestions(phrase: &str, intent: &Intent, facets: &Facets, empty: bool) -> Vec<Suggestion> {
    if !empty {
        return vec![];
    }

    let mut out = Vec::new();

    if !facets.ages.is_empty() {
        let low = facets
            .ages
            .iter()
            .map(|band| band.from)
            .min()
            .unwrap_or(18)
            .saturating_sub(10)
            .max(16);
        let high = (facets.ages.iter().map(|band| band.to).max().unwrap_or(44) + 10).min(99);
        let label = if high >= 99 {
            format!("{low}+")
        } else {
            format!("{low}-{high}")
        };

        out.push(Suggestion {
            label: format!("Widen age to {label}"),
            apply: serde_json::json!({ "age": format!("{low}-{high}") }),
        });
    }

    if facets.country.is_some() || intent.country.is_some() {
        out.push(Suggestion {
            label: "Remove country filter".into(),
            apply: serde_json::json!({ "country": "" }),
        });
    }

    if !facets.genders.is_empty() {
        out.push(Suggestion {
            label: "Any gender".into(),
            apply: serde_json::json!({ "gender": "" }),
        });
    }

    if facets.hair_color.is_some() {
        out.push(Suggestion {
            label: "Any hair colour".into(),
            apply: serde_json::json!({ "hair": "" }),
        });
    }

    out.push(Suggestion {
        label: "Ask Wise to find alternatives".into(),
        apply: serde_json::json!({
            "q": phrase, "gender": "", "age": "", "country": "", "hair": "", "loose": "1"
        }),
    });

    out
}

async fn facets_handler() -> laravel::Result<Json<FilterOptions>> {
    let options = GetFilterOptionsAction::new(PostgresTalentRepository)
        .execute()
        .await?;

    Ok(Json(options))
}

async fn profile_handler(Params(id): Params<i64>) -> laravel::Result<Json<TalentProfile>> {
    let profile = GetTalentProfileAction::new(PostgresTalentRepository)
        .execute(id)
        .await?
        .or_abort(404)?;

    Ok(Json(profile))
}

#[derive(Serialize)]
pub struct ReadPhoto {
    number: usize,
    label: &'static str,
    path: String,
}

/// The photos the AI read for this talent, numbered as it saw them, so "photo 5" in a trait's
/// evidence can be checked. Minors' photos are never read, so none are listed for them.
async fn photos_handler(Params(id): Params<i64>) -> laravel::Result<Json<Vec<ReadPhoto>>> {
    use crate::discovery::use_cases::contracts::TraitRepository;

    let Some((_, sections)) = PostgresTraitRepository
        .sources(&[id], true, 1)
        .await?
        .into_iter()
        .next()
    else {
        return Ok(Json(vec![]));
    };

    if !sections.adult() {
        return Ok(Json(vec![]));
    }

    Ok(Json(
        sections
            .photos
            .for_analysis(crate::discovery::use_cases::PHOTOS_PER_TALENT)
            .into_iter()
            .enumerate()
            .map(|(n, photo)| ReadPhoto {
                number: n + 1,
                label: photo.label,
                path: photo.path,
            })
            .collect(),
    ))
}

async fn page() -> Html<&'static str> {
    Html(include_str!("../../../../resources/search.html"))
}
