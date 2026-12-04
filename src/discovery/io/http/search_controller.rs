use laravel::axum::response::Html;
use laravel::prelude::*;
use laravel::routing::Router;
use serde::Serialize;

use crate::discovery::entities::{
    AgeBand, Facets, Intent, NameMatch, Scope, ScoredTalent, Weights,
};
use crate::discovery::io::ai::{LanguageModelQueryParser, VoyageEmbedder};
use crate::discovery::io::database::PostgresTalentRepository;
use crate::discovery::use_cases::contracts::TalentRepository;
use crate::discovery::use_cases::{
    FilterOptions, FindTalentByNameAction, GetFilterOptionsAction, SearchTalentsAction,
    SearchTalentsCommand,
};

fn search_talents()
-> SearchTalentsAction<PostgresTalentRepository, VoyageEmbedder, LanguageModelQueryParser> {
    SearchTalentsAction::new(
        PostgresTalentRepository,
        VoyageEmbedder,
        LanguageModelQueryParser,
    )
}

fn find_by_name() -> FindTalentByNameAction<PostgresTalentRepository> {
    FindTalentByNameAction::new(PostgresTalentRepository)
}

pub fn routes(route: &mut Router) {
    route.get("/", page);
    route.get("/search", search_handler);
    route.get("/facets", facets_handler);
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
    let phrase = input.q.trim().to_string();

    let facets = Facets {
        genders: parse_list(&input.gender),
        ages: parse_ages(&input.age),
        country: input.country.clone().filter(|c| !c.is_empty()),
        hair_color: input.hair.clone().filter(|h| !h.is_empty()),
        scope: match input.scope.as_deref() {
            Some("photos") => Scope::WithPhoto,
            _ => Scope::Everyone,
        },
    };

    let found = find_by_name().execute(&phrase).await?;

    if found.is_name_query {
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
                ..Weights::default()
            },
            limit: 24,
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
        unknown_name: found.unknown_name,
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

async fn page() -> Html<&'static str> {
    Html(include_str!("../../../../resources/search.html"))
}
