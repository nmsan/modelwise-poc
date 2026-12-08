use serde::{Deserialize, Serialize};

use super::traits::{Strength, TraitRequirement};

/// Where a talent is based, for "EU-based", "Schengen", "Europe incl. UK". Country names as the
/// roster stores them. Look regions ("Southern European look") are looks, not these.
pub fn region_countries(region: &str) -> Option<&'static [&'static str]> {
    const EU: &[&str] = &[
        "austria", "belgium", "bulgaria", "croatia", "cyprus", "czech republic", "czechia",
        "denmark", "estonia", "finland", "france", "germany", "greece", "hungary", "ireland",
        "italy", "latvia", "lithuania", "luxembourg", "malta", "netherlands", "poland",
        "portugal", "romania", "slovakia", "slovenia", "spain", "sweden",
    ];
    const EU_UK: &[&str] = &[
        "austria", "belgium", "bulgaria", "croatia", "cyprus", "czech republic", "czechia",
        "denmark", "estonia", "finland", "france", "germany", "greece", "hungary", "ireland",
        "italy", "latvia", "lithuania", "luxembourg", "malta", "netherlands", "poland",
        "portugal", "romania", "slovakia", "slovenia", "spain", "sweden", "united kingdom",
    ];
    const SCHENGEN: &[&str] = &[
        "austria", "belgium", "bulgaria", "croatia", "czech republic", "czechia", "denmark",
        "estonia", "finland", "france", "germany", "greece", "hungary", "iceland", "italy",
        "latvia", "liechtenstein", "lithuania", "luxembourg", "malta", "netherlands", "norway",
        "poland", "portugal", "romania", "slovakia", "slovenia", "spain", "sweden",
        "switzerland",
    ];
    const EUROPE: &[&str] = &[
        "albania", "austria", "belgium", "bosnia and herzegovina", "bulgaria", "croatia",
        "cyprus", "czech republic", "czechia", "denmark", "estonia", "finland", "france",
        "germany", "greece", "hungary", "iceland", "ireland", "italy", "latvia", "liechtenstein",
        "lithuania", "luxembourg", "malta", "moldova republic of", "montenegro", "netherlands",
        "north macedonia", "norway", "poland", "portugal", "romania", "serbia", "slovakia",
        "slovenia", "spain", "sweden", "switzerland", "ukraine", "united kingdom",
    ];
    const BENELUX: &[&str] = &["belgium", "netherlands", "luxembourg"];
    const DACH: &[&str] = &["germany", "austria", "switzerland"];
    const NORDICS: &[&str] = &["denmark", "finland", "iceland", "norway", "sweden"];
    const SOUTHERN_EUROPE: &[&str] = &["spain", "portugal", "italy", "greece", "malta", "cyprus"];

    Some(match region.trim() {
        "eu" | "european union" => EU,
        "eu or uk" | "eu and uk" | "eu incl uk" | "eu including uk" => EU_UK,
        "schengen" | "schengen area" => SCHENGEN,
        "europe" | "european" | "europe incl uk" | "europe including uk" => EUROPE,
        "benelux" => BENELUX,
        "dach" => DACH,
        "nordics" | "scandinavia" => NORDICS,
        "southern europe" => SOUTHERN_EUROPE,
        _ => return None,
    })
}

/// Colour and pattern words a garment value may carry. Kept only when the caster typed them.
const SHADES: &[&str] = &[
    "black", "white", "gray", "dark", "light", "navy", "blue", "red", "green", "yellow", "orange",
    "purple", "pink", "brown", "beige", "cream", "olive", "khaki", "tan", "maroon", "burgundy",
    "teal", "turquoise", "gold", "silver", "neon", "bright", "pale", "pastel", "striped",
    "patterned", "checked", "plaid", "pinstripe", "floral", "printed", "multicolored", "colorful",
];

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Intent {
    #[serde(default, deserialize_with = "lenient_string")]
    pub terms: String,
    #[serde(default, deserialize_with = "lenient_text")]
    pub gender: Option<String>,
    #[serde(default, deserialize_with = "lenient_number")]
    pub height_min: Option<f64>,
    #[serde(default, deserialize_with = "lenient_number")]
    pub height_max: Option<f64>,
    #[serde(default, deserialize_with = "lenient_int")]
    pub age_min: Option<i32>,
    #[serde(default, deserialize_with = "lenient_int")]
    pub age_max: Option<i32>,
    #[serde(default, deserialize_with = "lenient_text")]
    pub country: Option<String>,
    #[serde(default, deserialize_with = "lenient_text")]
    pub hair_color: Option<String>,
    #[serde(default, deserialize_with = "lenient_text")]
    pub eye_color: Option<String>,
    #[serde(default, deserialize_with = "lenient_text")]
    pub ethnicity: Option<String>,
    #[serde(default)]
    pub tattoos: Option<bool>,
    #[serde(default, deserialize_with = "lenient_list")]
    pub unmapped: Vec<String>,

    /// Words to find literally in profiles and tags. Matched as alternatives, not all at once.
    #[serde(default, deserialize_with = "lenient_list")]
    pub keywords: Vec<String>,
    /// The soft half restated for the meaning search: affirmative, with no negations, because
    /// embeddings read "no hair" as close to "black hair".
    #[serde(default, deserialize_with = "lenient_string")]
    pub meaning: String,
    /// What a matching photo would show, for the photo search.
    #[serde(default, deserialize_with = "lenient_string")]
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
    #[serde(default, deserialize_with = "lenient_requirements")]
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
    #[serde(default, deserialize_with = "lenient_text")]
    pub hair_color: Option<String>,
    #[serde(default, deserialize_with = "lenient_text")]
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
            let says_nothing = matches!(read.value.as_str(), "none visible" | "no visible" | "not visible")
                // What a reference photo's model wears is incidental, not the look being cast.
                || read.facet.starts_with("wearing.");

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

    /// Ethnicity filters on what talents stated, in either place they could state it: the
    /// ethnicity field (filled by few) or the "looks" tags. A hard filter on the field alone
    /// would hide everyone who left it blank, so the wish becomes a trait group instead, and a
    /// talent with neither on record is shown to confirm.
    pub fn release_sparse_columns(&mut self) {
        use super::traits::{Strength, value_key};

        let Some(ethnicity) = self.ethnicity.take() else {
            return;
        };

        let stated_already = self
            .traits
            .iter()
            .any(|t| matches!(t.facet.as_str(), "ethnicity" | "looks.type" | "look.type"));
        if stated_already {
            return;
        }

        let value = value_key(&ethnicity);
        let spaced = value.replace('-', " ");
        for facet in ["ethnicity", "looks.type", "look.type"] {
            for value in [&value, &spaced] {
                if !self.traits.iter().any(|t| t.facet == facet && &t.value == value) {
                    self.traits.push(TraitRequirement {
                        facet: facet.into(),
                        value: value.clone(),
                        strength: Strength::Must,
                        group: Some("ethnicity".into()),
                    });
                }
            }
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
    /// Hold the parsed requirements to what the caster actually typed.
    ///
    /// A garment keeps only the colours and patterns they wrote: the parser copies coloured
    /// registry values ("black suit"), and "someone in a suit" must find every suit. And several
    /// required values of one facet, ungrouped, are alternatives: nobody wears a black suit and
    /// a dark suit at once, or has two hair colours.
    pub fn as_asked(&mut self, phrase: &str) {
        use super::traits::Strength;

        let typed: Vec<String> = phrase
            .to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(|w| if w == "grey" { "gray".to_string() } else { w.to_string() })
            .collect();

        // Personality and vibe are guesses from photos or the caster's taste: they rank, never
        // filter.
        for requirement in &mut self.traits {
            let soft = matches!(
                requirement.facet.split('.').next().unwrap_or_default(),
                "vibe" | "personality" | "presence" | "attitude" | "energy" | "charisma" | "character"
            ) || requirement.facet == "look.style";

            if soft && requirement.strength == Strength::Must {
                requirement.strength = Strength::Prefer;
            }
        }

        // "Based in the EU" is a list of countries.
        let mut expanded = Vec::new();
        for requirement in std::mem::take(&mut self.traits) {
            match (requirement.facet.as_str(), region_countries(&requirement.value)) {
                ("location.region", Some(countries)) => {
                    let group = requirement.group.clone().unwrap_or_else(|| format!("region {}", requirement.value));
                    expanded.extend(countries.iter().map(|country| TraitRequirement {
                        facet: "location.country".into(),
                        value: (*country).into(),
                        strength: requirement.strength,
                        group: Some(group.clone()),
                    }));
                }
                _ => expanded.push(requirement),
            }
        }
        self.traits = expanded;

        for requirement in &mut self.traits {
            if requirement.facet.starts_with("wearing.") {
                requirement.value = requirement
                    .value
                    .split_whitespace()
                    .filter(|word| !SHADES.contains(word) || typed.iter().any(|t| t == word))
                    .collect::<Vec<_>>()
                    .join(" ");
            }
        }

        let mut seen = Vec::new();
        self.traits.retain(|r| {
            let key = (r.facet.clone(), r.value.clone(), r.strength);
            !r.value.is_empty() && !seen.contains(&key) && {
                seen.push(key);
                true
            }
        });

        let ungrouped_musts: Vec<String> = self
            .traits
            .iter()
            .filter(|r| r.strength == Strength::Must && r.group.is_none())
            .map(|r| r.facet.clone())
            .collect();

        for requirement in &mut self.traits {
            let alike = ungrouped_musts.iter().filter(|f| **f == requirement.facet).count();

            // Only where a person holds one value: "Dutch and English" are both needed.
            let one_value = super::traits::absence(&requirement.facet)
                == super::traits::Absence::OtherValueRulesOut;

            if one_value && requirement.strength == Strength::Must && requirement.group.is_none() && alike > 1 {
                requirement.group = Some(format!("{} options", requirement.facet));
            }
        }
    }

    pub fn normalize_traits(&mut self) {
        self.traits = std::mem::take(&mut self.traits)
            .into_iter()
            .filter_map(TraitRequirement::normalized)
            .collect();
        self.tattoos_as_the_traits_say();
    }

    /// The parser sometimes sets the tattoo column the wrong way round beside a trait that says
    /// it plainly ("avoid tattoos: yes" with tattoos true). The trait is the clearer reading, and
    /// a wrong column silently drops most of the roster, so the trait wins.
    fn tattoos_as_the_traits_say(&mut self) {
        let said = self.traits.iter().find_map(|t| {
            if t.facet != "tattoos" {
                return None;
            }
            let yes = matches!(t.value.as_str(), "yes" | "true" | "tattooed" | "has tattoos");
            let no = matches!(t.value.as_str(), "no" | "none" | "false" | "no tattoos");
            match t.strength {
                Strength::Avoid if yes => Some(false),
                Strength::Must if no => Some(false),
                Strength::Must if yes => Some(true),
                _ => None,
            }
        });

        if let (Some(column), Some(said)) = (self.tattoos, said) {
            if column != said {
                self.tattoos = Some(said);
            }
        }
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
            facet if facet == "age" || facet.starts_with("age.") => {
                self.age_min.is_some() || self.age_max.is_some()
            }
            // The height column filters every talent who recorded one; a "height.min: 185" trait
            // beside it would only mark them all as unconfirmed.
            facet if facet == "height" || facet.starts_with("height.") => {
                self.height_min.is_some() || self.height_max.is_some()
            }
            "location.country" => self.country.is_some(),
            "hair.color" => self.hair_color.is_some(),
            "eye.color" => self.eye_color.is_some(),
            // Not tattoos: the column keeps the talents who stated "no", and the trait filter still
            // flags those whose photos show tattoos, rather than hiding or ignoring them.
            "ethnicity" => self.ethnicity.is_some(),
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

/// Requirements as the parser writes them, forgiving its shapes: a value may come as a number
/// (16), a list (["brown", "black"]: alternatives, so one group) or text. A malformed entry
/// costs only itself, never the whole reading.
fn lenient_requirements<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<TraitRequirement>, D::Error> {
    use serde_json::Value;

    let entries = Option::<Vec<Value>>::deserialize(deserializer)?.unwrap_or_default();
    let mut requirements = Vec::new();

    for entry in entries {
        let Some(facet) = entry.get("facet").and_then(Value::as_str) else {
            continue;
        };
        let strength = entry
            .get("strength")
            .cloned()
            .and_then(|s| serde_json::from_value(s).ok())
            .unwrap_or_default();
        let group = entry.get("group").and_then(|g| match g {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        });
        let text = |v: &Value| match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            Value::Bool(b) => Some(if *b { "yes" } else { "no" }.to_string()),
            _ => None,
        };

        let values: Vec<String> = match entry.get("value") {
            Some(Value::Array(items)) => items.iter().filter_map(text).collect(),
            Some(value) => text(value).into_iter().collect(),
            None => vec![],
        };
        let group = match (group, values.len()) {
            (Some(group), _) => Some(group),
            (None, n) if n > 1 => Some(format!("{facet} options")),
            (None, _) => None,
        };

        requirements.extend(values.into_iter().map(|value| TraitRequirement {
            facet: facet.to_string(),
            value,
            strength,
            group: group.clone(),
        }));
    }

    Ok(requirements)
}

/// One text value as the parser writes it. A list means alternatives ("brown" or "black"), which
/// one column value can't hold: it is dropped here, and the trait requirements carry the
/// alternatives instead.
fn lenient_text<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    use serde_json::Value;

    Ok(match Option::<Value>::deserialize(deserializer)? {
        Some(Value::String(s)) => Some(s),
        Some(Value::Number(n)) => Some(n.to_string()),
        Some(Value::Array(items)) if items.len() == 1 => items[0].as_str().map(str::to_string),
        _ => None,
    })
}

fn lenient_list<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<String>, D::Error> {
    use serde_json::Value;

    Ok(match Option::<Value>::deserialize(deserializer)? {
        Some(Value::Array(items)) => items
            .into_iter()
            .filter_map(|v| match v {
                Value::String(s) => Some(s),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
            .collect(),
        Some(Value::String(s)) => vec![s],
        _ => vec![],
    })
}

fn lenient_number<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<f64>, D::Error> {
    use serde_json::Value;

    Ok(match Option::<Value>::deserialize(deserializer)? {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => s.trim().trim_end_matches("cm").trim().parse().ok(),
        _ => None,
    })
}

fn lenient_string<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Ok(lenient_list(deserializer)?.join(", "))
}

fn lenient_int<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<i32>, D::Error> {
    use serde_json::Value;

    Ok(match Option::<Value>::deserialize(deserializer)? {
        Some(Value::Number(n)) => n.as_f64().map(|n| n.round() as i32),
        Some(Value::String(s)) => s.trim().parse::<f64>().ok().map(|n| n.round() as i32),
        _ => None,
    })
}
