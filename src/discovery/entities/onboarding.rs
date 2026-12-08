//! A talent's onboarding, grouped by onboarding step, and the traits that need no AI to read.
//!
//! Structured answers (gender, a skill tag, a yes/no) become traits directly. Answers that are
//! free text, or that only a picture shows, are handed to the AI analyzers instead, one section
//! at a time.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::traits::{Section, Trait, TraitKind, value_key};

/// Only adults' photos are analyzed. Minors stay searchable on what they stated.
pub const PHOTOS_FROM_AGE: i64 = 18;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct OnboardingSections {
    #[serde(default)]
    pub personal: Personal,
    #[serde(default)]
    pub characteristics: Map<String, Value>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub skills: Vec<String>,
    #[serde(default)]
    pub socials: Socials,
    #[serde(default, deserialize_with = "nullable_list")]
    pub exclusive_countries: Vec<String>,
    #[serde(default)]
    pub professional: Professional,
    #[serde(default)]
    pub photos: Photos,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Personal {
    pub gender: Option<String>,
    pub age: Option<i64>,
    pub city: Option<String>,
    pub country: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Socials {
    #[serde(default, deserialize_with = "flag")]
    pub instagram: bool,
    #[serde(default, deserialize_with = "flag")]
    pub tiktok: bool,
    #[serde(default, deserialize_with = "flag")]
    pub website: bool,
    #[serde(default, deserialize_with = "flag")]
    pub showreel: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Professional {
    #[serde(default, deserialize_with = "nullable_list")]
    pub experience: Vec<String>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub professions: Vec<String>,
    pub other_categories: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Photos {
    pub profile: Option<String>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub portfolio: Vec<String>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub activities: Vec<String>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub tattoos: Vec<String>,
    #[serde(default, deserialize_with = "nullable_list")]
    pub piercings: Vec<String>,
}

/// A photo to analyze, with what it is: "profile picture", "portfolio", "activity", ...
#[derive(Clone, Debug, PartialEq)]
pub struct LabelledPhoto {
    pub label: &'static str,
    pub path: String,
}

impl Photos {
    /// The photos the vision analyzer sees, profile first, at most `limit`.
    pub fn for_analysis(&self, limit: usize) -> Vec<LabelledPhoto> {
        let profile = self
            .profile
            .iter()
            .map(|path| ("profile picture", path.clone()));
        let rest = [
            ("portfolio", &self.portfolio, 4),
            ("activity", &self.activities, 2),
            ("tattoo close-up", &self.tattoos, 2),
            ("piercing close-up", &self.piercings, 1),
        ]
        .into_iter()
        .flat_map(|(label, paths, take)| paths.iter().take(take).map(move |p| (label, p.clone())));

        profile
            .chain(rest)
            .filter(|(_, path)| !path.trim().is_empty())
            .take(limit)
            .map(|(label, path)| LabelledPhoto { label, path })
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.profile.is_none()
            && self.portfolio.is_empty()
            && self.activities.is_empty()
            && self.tattoos.is_empty()
            && self.piercings.is_empty()
    }
}

impl OnboardingSections {
    pub fn adult(&self) -> bool {
        self.personal.age.is_some_and(|age| age >= PHOTOS_FROM_AGE)
    }

    /// Whether the characteristics step holds anything for the analyzer to read.
    pub fn has_characteristics(&self) -> bool {
        self.characteristics.values().any(|v| !v.is_null())
    }

    pub fn has_professional_background(&self) -> bool {
        !self.professional.experience.is_empty()
            || !self.professional.professions.is_empty()
            || self
                .professional
                .other_categories
                .as_deref()
                .is_some_and(|text| !text.trim().is_empty())
    }

    /// Step 1, personal details: recorded facts only. Names and contact details are never here.
    pub fn personal_traits(&self) -> Vec<Trait> {
        let p = &self.personal;
        let section = Section::Personal;

        [
            p.gender.as_deref().map(|g| ("gender", g.to_string())),
            p.age.map(|age| ("age.band", age_band(age).to_string())),
            p.country.as_deref().map(|c| ("location.country", c.to_string())),
            p.city.as_deref().map(|c| ("location.city", c.to_string())),
        ]
        .into_iter()
        .flatten()
        .filter(|(_, value)| !value_key(value).is_empty())
        .map(|(facet, value)| Trait::new(facet, &value, TraitKind::Fact, section))
        .collect()
    }

    /// Step 4, skills: the tags as stated. Activity photos are read by the photo analyzer.
    pub fn skill_traits(&self) -> Vec<Trait> {
        self.skills
            .iter()
            .filter(|tag| !value_key(tag).is_empty())
            .map(|tag| {
                Trait::new("skill", tag, TraitKind::Skill, Section::Skills).evidence(tag.trim())
            })
            .collect()
    }

    /// Step 5, socials: which channels the talent has, never the handles.
    pub fn social_traits(&self) -> Vec<Trait> {
        let s = &self.socials;

        [
            (s.instagram, "instagram"),
            (s.tiktok, "tiktok"),
            (s.website, "website"),
            (s.showreel, "showreel"),
        ]
        .into_iter()
        .filter(|(has, _)| *has)
        .map(|(_, channel)| Trait::new("has", channel, TraitKind::Fact, Section::Socials))
        .collect()
    }

    /// Step 7, exclusive countries: contracts that limit where a talent can be booked.
    pub fn exclusivity_traits(&self) -> Vec<Trait> {
        self.exclusive_countries
            .iter()
            .filter(|c| !value_key(c).is_empty())
            .map(|country| {
                Trait::new(
                    "exclusive.country",
                    country,
                    TraitKind::Availability,
                    Section::ExclusiveCountries,
                )
            })
            .collect()
    }
}

fn age_band(age: i64) -> &'static str {
    match age {
        ..=12 => "child",
        13..=17 => "teen",
        18..=24 => "18-24",
        25..=34 => "25-34",
        35..=44 => "35-44",
        45..=59 => "45-59",
        _ => "60+",
    }
}

/// MySQL's `JSON_ARRAYAGG` gives `null`, not `[]`, when nothing matched.
fn nullable_list<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<Vec<Option<String>>>::deserialize(deserializer)?;

    Ok(value.unwrap_or_default().into_iter().flatten().collect())
}

/// MySQL booleans arrive as `true`, `1` or `null`.
fn flag<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(match Value::deserialize(deserializer)? {
        Value::Bool(b) => b,
        Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
        _ => false,
    })
}
