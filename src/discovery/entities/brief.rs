//! A casting brief split into the roles it asks for.
//!
//! Real briefs hold several roles in one email ("a mother 35-40, her daughter 8-10, a grandfather
//! 70+"), plus logistics no roster can answer (dates, fees, buyout). Each role becomes its own
//! search, written as the caster would type it, with the brief-wide wishes (region, languages,
//! licence) repeated in every role so no search loses them.

use serde::{Deserialize, Serialize};

/// More roles than this is a brief misread, not a brief.
pub const MOST_ROLES: usize = 10;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct BriefRole {
    /// Short name for the role, such as "Mother, 35-40".
    #[serde(default)]
    pub title: String,
    /// How many people the brief wants for it, when it says.
    #[serde(default, deserialize_with = "lenient_count")]
    pub people: Option<u32>,
    /// The role as one search request in the caster's words.
    #[serde(default)]
    pub search: String,
    /// What the brief asks that no search can check: dates, fees, buyout, availability.
    #[serde(default, deserialize_with = "lenient_notes")]
    pub not_searched: Vec<String>,
}

impl BriefRole {
    /// Drop roles with nothing to search, trim the rest, and keep at most [`MOST_ROLES`].
    pub fn tidy(roles: Vec<BriefRole>) -> Vec<BriefRole> {
        roles
            .into_iter()
            .filter_map(|mut role| {
                role.search = role.search.trim().to_string();
                role.title = role.title.trim().to_string();
                if role.search.is_empty() {
                    return None;
                }
                if role.title.is_empty() {
                    role.title = role.search.chars().take(40).collect();
                }
                role.not_searched = role
                    .not_searched
                    .into_iter()
                    .map(|note| note.trim().to_string())
                    .filter(|note| !note.is_empty())
                    .collect();
                Some(role)
            })
            .take(MOST_ROLES)
            .collect()
    }
}

fn lenient_count<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    Ok(match value {
        serde_json::Value::Number(n) => n.as_u64().map(|n| n as u32),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    })
}

fn lenient_notes<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    Ok(match value {
        serde_json::Value::Array(items) => items
            .into_iter()
            .filter_map(|item| match item {
                serde_json::Value::String(s) => Some(s),
                serde_json::Value::Null => None,
                other => Some(other.to_string()),
            })
            .collect(),
        serde_json::Value::String(s) => vec![s],
        _ => vec![],
    })
}
