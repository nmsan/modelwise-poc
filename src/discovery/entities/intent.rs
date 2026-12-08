use serde::{Deserialize, Serialize};

use super::traits::TraitRequirement;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Intent {
    #[serde(default)]
    pub terms: String,
    #[serde(default)]
    pub gender: Option<String>,
    #[serde(default)]
    pub height_min: Option<f64>,
    #[serde(default)]
    pub height_max: Option<f64>,
    #[serde(default)]
    pub age_min: Option<i32>,
    #[serde(default)]
    pub age_max: Option<i32>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub hair_color: Option<String>,
    #[serde(default)]
    pub eye_color: Option<String>,
    #[serde(default)]
    pub ethnicity: Option<String>,
    #[serde(default)]
    pub tattoos: Option<bool>,
    #[serde(default)]
    pub unmapped: Vec<String>,

    /// Words to find literally in profiles and tags. Matched as alternatives, not all at once.
    #[serde(default)]
    pub keywords: Vec<String>,
    /// The soft half restated for the meaning search: affirmative, with no negations, because
    /// embeddings read "no hair" as close to "black hair".
    #[serde(default)]
    pub meaning: String,
    /// What a matching photo would show, for the photo search.
    #[serde(default)]
    pub photo: String,
    /// Recorded values the caster implied but did not state plainly. They boost, never exclude.
    #[serde(default)]
    pub prefer: Preferences,
    /// How much the request is about how someone looks, which sets how much photos count.
    #[serde(default)]
    pub look: Look,
    /// The request in trait terms: what the talent should have, and what they should not.
    /// Read from the meaning of the whole sentence, so "not having hair" is a requirement for a
    /// shaved or bald head, not a mention of hair.
    #[serde(default)]
    pub traits: Vec<TraitRequirement>,
    #[serde(default)]
    pub parsed: bool,
    #[serde(default)]
    pub adults_by_default: bool,
}

/// Soft preferences on recorded fields. A talent whose record matches ranks higher; a talent whose
/// record doesn't is still shown, since records are not always filled in the same way.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Preferences {
    #[serde(default)]
    pub hair_color: Option<String>,
    #[serde(default)]
    pub eye_color: Option<String>,
}

impl Preferences {
    pub fn is_empty(&self) -> bool {
        self.hair_color.is_none() && self.eye_color.is_none()
    }

    /// The share of stated preferences the talent's record meets, from 0 to 1.
    pub fn met_by(&self, hair_color: Option<&str>, eye_color: Option<&str>) -> f64 {
        let checks = [(&self.hair_color, hair_color), (&self.eye_color, eye_color)];
        let stated = checks.iter().filter(|(wanted, _)| wanted.is_some()).count();

        if stated == 0 {
            return 0.0;
        }

        let met = checks
            .iter()
            .filter(|(wanted, recorded)| match (wanted, recorded) {
                (Some(wanted), Some(recorded)) => {
                    recorded.to_lowercase().contains(&wanted.to_lowercase())
                }
                _ => false,
            })
            .count();

        met as f64 / stated as f64
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    /// The request is mostly about appearance: "bald", "edgy", "freckles".
    High,
    #[default]
    Normal,
    /// The request is mostly about facts or skills: "Belgian actor, 30".
    Low,
}

impl Look {
    /// What the photo weight is multiplied by.
    pub fn photo_factor(self) -> f64 {
        match self {
            Look::High => 2.0,
            Look::Normal => 1.0,
            Look::Low => 0.5,
        }
    }
}

impl Intent {
    /// Let traits decide hair and eye colour when the registry knows the requested value.
    ///
    /// The recorded columns hold the list choice, so a shade typed into the "other" box
    /// ("strawberry blonde") reads as `other` there and a hard filter on it excludes the very
    /// talents asked for. The trait registry holds what the box says. When `known` reports a
    /// colour is described there, the hard filter becomes a preference and the trait ranks.
    pub fn soften_colours(&mut self, known: impl Fn(&str, &str) -> bool) {
        if let Some(hair) = self.hair_color.clone() {
            if known("hair.color", &hair) {
                self.hair_color = None;
                self.prefer.hair_color.get_or_insert(hair);
            }
        }

        if let Some(eyes) = self.eye_color.clone() {
            if known("eye.color", &eyes) {
                self.eye_color = None;
                self.prefer.eye_color.get_or_insert(eyes);
            }
        }
    }

    /// A search from a reference photo alone: what it shows, as preferences. Nothing is
    /// required, so the talents most like the photo come first and nobody is left out for one
    /// difference.
    pub fn from_photo(pictured: &[super::traits::Trait]) -> Self {
        let mut intent = Self {
            terms: "reference photo".into(),
            parsed: true,
            look: Look::High,
            ..Self::default()
        };

        intent.prefer_pictured(pictured);
        intent.meaning = intent
            .traits
            .iter()
            .map(TraitRequirement::label)
            .collect::<Vec<_>>()
            .join(", ");

        intent
    }

    /// What a reference photo shows, added as preferences. A look the caster also typed keeps
    /// the typed version: their words are the request, the photo only fills in the rest.
    pub fn prefer_pictured(&mut self, pictured: &[super::traits::Trait]) {
        use super::traits::{FILTER_CONFIDENCE, Strength};

        for read in pictured {
            // "tattoo size: none visible" describes nothing; "tattoos: no" already says it.
            let says_nothing = matches!(read.value.as_str(), "none visible" | "no visible" | "not visible");

            if read.confidence < FILTER_CONFIDENCE
                || says_nothing
                || self.traits.iter().any(|t| t.facet == read.facet)
            {
                continue;
            }

            self.traits.push(TraitRequirement {
                facet: read.facet.clone(),
                value: read.value.clone(),
                strength: Strength::Prefer,
                group: None,
            });
        }
    }

    /// A colour that is only one way of meeting a wish (hair colour "none" for a bald head, which
    /// a shaved talent may also be) can't filter on its own: the column would drop the shaved
    /// talents who recorded the colour their hair grows in. The trait group decides instead.
    pub fn release_grouped_colours(&mut self) {
        use super::traits::value_key;

        for (facet, column) in [
            ("hair.color", &mut self.hair_color),
            ("eye.color", &mut self.eye_color),
        ] {
            let grouped = column.as_deref().is_some_and(|colour| {
                let colour = value_key(colour);
                self.traits
                    .iter()
                    .any(|t| t.facet == facet && t.value == colour && t.group.is_some())
            });

            if grouped {
                *column = None;
            }
        }
    }

    /// A hard hair or eye colour, stated as a trait requirement too when the parser didn't, so
    /// the registry can decide it (see `soften_colours`).
    pub fn colours_as_traits(&mut self) {
        use super::traits::{Strength, value_key};

        for (facet, value) in [
            ("hair.color", self.hair_color.clone()),
            ("eye.color", self.eye_color.clone()),
        ] {
            let Some(value) = value else { continue };
            let value = value_key(&value);

            if !self.traits.iter().any(|t| t.facet == facet && t.value == value) {
                self.traits.push(TraitRequirement {
                    facet: facet.into(),
                    value,
                    strength: Strength::Must,
                    group: None,
                });
            }
        }
    }

    /// Drop requirements the parser left empty and tidy the rest into registry form.
    pub fn normalize_traits(&mut self) {
        self.traits = std::mem::take(&mut self.traits)
            .into_iter()
            .filter_map(TraitRequirement::normalized)
            .collect();
    }

    /// The text for keyword search: the parser's keywords as alternatives, or the raw phrase
    /// when nothing was parsed.
    pub fn keyword_query(&self) -> String {
        if !self.keywords.is_empty() {
            return self
                .keywords
                .iter()
                .map(|word| word.trim())
                .filter(|word| !word.is_empty())
                .collect::<Vec<_>>()
                .join(" or ");
        }

        if self.parsed { String::new() } else { self.terms.clone() }
    }

    /// The text for the meaning search.
    pub fn meaning_query(&self) -> &str {
        if self.meaning.trim().is_empty() { &self.terms } else { &self.meaning }
    }

    /// The text for the photo search.
    pub fn photo_query(&self) -> &str {
        if self.photo.trim().is_empty() { self.meaning_query() } else { &self.photo }
    }

    pub fn unparsed(phrase: &str) -> Self {
        Self {
            terms: phrase.to_string(),
            ..Self::default()
        }
    }

    /// Whether a column filter already decides this trait facet. Those columns cover every
    /// talent, analyzed or not, so the trait filter leaves them alone.
    pub fn column_decides(&self, facet: &str) -> bool {
        match facet {
            "gender" => self.gender.is_some(),
            "age.band" => self.age_min.is_some() || self.age_max.is_some(),
            "location.country" => self.country.is_some(),
            "hair.color" => self.hair_color.is_some(),
            "eye.color" => self.eye_color.is_some(),
            "ethnicity" => self.ethnicity.is_some(),
            "tattoos" => self.tattoos.is_some(),
            _ => false,
        }
    }

    pub fn has_hard_constraints(&self) -> bool {
        self.gender.is_some()
            || self.height_min.is_some()
            || self.height_max.is_some()
            || self.age_min.is_some()
            || self.age_max.is_some()
            || self.country.is_some()
            || self.hair_color.is_some()
            || self.eye_color.is_some()
            || self.ethnicity.is_some()
            || self.tattoos.is_some()
    }
}
