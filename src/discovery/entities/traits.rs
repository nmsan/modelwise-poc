//! The open trait model shared by talents and searches.
//!
//! A talent is described by trait statements read from their onboarding sections and photos:
//! "hair.color is strawberry blonde, from characteristics, stated by the talent". A search is
//! described by requirements in the same terms: "face.nose should be small". Both sides use the
//! same registry of facets and values, so matching compares like with like.
//!
//! Nothing here knows about the database or any AI provider.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Which onboarding section, or which kind of analysis, a trait came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    Personal,
    Characteristics,
    Skills,
    Socials,
    ExclusiveCountries,
    Professional,
    Photos,
}

impl Section {
    pub fn as_str(self) -> &'static str {
        match self {
            Section::Personal => "personal",
            Section::Characteristics => "characteristics",
            Section::Skills => "skills",
            Section::Socials => "socials",
            Section::ExclusiveCountries => "exclusive_countries",
            Section::Professional => "professional",
            Section::Photos => "photos",
        }
    }

    /// Whether the talent stated traits from this section themselves. Only stated traits may
    /// ever filter; traits read from photos or inferred from free text only rank.
    pub fn self_reported(self) -> bool {
        !matches!(self, Section::Photos)
    }
}

/// What kind of thing a facet describes. Decides how a search may use it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraitKind {
    /// A recorded fact: gender, location, measurements.
    Fact,
    /// How someone looks: hair, face, build, style.
    #[default]
    Appearance,
    /// Something they can do: a sport, a language, an instrument.
    Skill,
    /// Work they have done: runway, commercial, presenting.
    Experience,
    /// Availability and contracts: exclusive countries.
    Availability,
}

impl TraitKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TraitKind::Fact => "fact",
            TraitKind::Appearance => "appearance",
            TraitKind::Skill => "skill",
            TraitKind::Experience => "experience",
            TraitKind::Availability => "availability",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            "fact" => TraitKind::Fact,
            "skill" => TraitKind::Skill,
            "experience" => TraitKind::Experience,
            "availability" => TraitKind::Availability,
            _ => TraitKind::Appearance,
        }
    }
}

/// One statement about a talent, as an analyzer produced it, before it joins the registry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trait {
    pub facet: String,
    pub value: String,
    #[serde(default, deserialize_with = "lenient_kind")]
    pub kind: TraitKind,
    /// 0..1. A stated fact is 1; a photo read depends on how clearly the photos show it.
    #[serde(default = "full_confidence")]
    pub confidence: f64,
    /// The words or photo that justify the trait, for review and for explaining a match.
    #[serde(default)]
    pub evidence: Option<String>,
    #[serde(skip)]
    pub section: Option<Section>,
}

fn full_confidence() -> f64 {
    1.0
}

/// A model may write a kind outside the list ("profession"); read it as the nearest kind
/// rather than dropping the trait.
fn lenient_kind<'de, D>(deserializer: D) -> Result<TraitKind, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = Option::<String>::deserialize(deserializer)?.unwrap_or_default();

    Ok(match raw.trim().to_lowercase().as_str() {
        "profession" | "work" => TraitKind::Experience,
        "language" | "ability" => TraitKind::Skill,
        other => TraitKind::parse(other),
    })
}

impl Trait {
    pub fn new(facet: &str, value: &str, kind: TraitKind, section: Section) -> Self {
        Self {
            facet: facet_key(facet),
            value: value_key(value),
            kind,
            confidence: 1.0,
            evidence: None,
            section: Some(section),
        }
    }

    pub fn evidence(mut self, evidence: impl Into<String>) -> Self {
        self.evidence = Some(evidence.into());
        self
    }

    /// Tidy an analyzer's raw output: canonical keys, confidence in range, owned by `section`.
    pub fn normalized(mut self, section: Section) -> Option<Self> {
        self.facet = facet_key(&self.facet);
        self.value = value_key(&self.value);
        self.confidence = self.confidence.clamp(0.0, 1.0);
        self.section = Some(section);

        let empty = self.facet.is_empty() || self.value.is_empty();

        if section == Section::Photos && !allowed_from_photos(&self.facet) {
            return None;
        }

        let unknown = matches!(self.value.as_str(), "unknown" | "n/a" | "none given" | "null");

        (!empty && !unknown && self.confidence > 0.0).then_some(self)
    }
}

/// Facets a photo may never set, whatever the model writes: facts the talent states themselves,
/// and characteristics a search must never infer from a picture.
pub fn allowed_from_photos(facet: &str) -> bool {
    let root = facet.split('.').next().unwrap_or(facet);

    !matches!(
        root,
        "gender" | "sex" | "age" | "ethnicity" | "race" | "religion" | "health" | "disability"
            | "sexuality" | "attractiveness" | "weight" | "nationality"
    ) && !matches!(facet, "look.type" | "skin.color" | "skin.tone" | "skin.colour")
}

/// `"Hair Colour"` and `"hair_color"` both become `hair.colour` / `hair.color`: lower case,
/// dots between parts, no spaces.
pub fn facet_key(facet: &str) -> String {
    facet
        .trim()
        .to_lowercase()
        .split(|c: char| c == '.' || c == '_' || c == '-' || c.is_whitespace() || c == '/')
        .filter(|part| !part.is_empty())
        .map(|part| match part {
            "colour" => "color",
            "colours" | "colors" => "color",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(".")
}

/// Values are lower case with single spaces, and emoji or stray symbols removed, so the
/// "Surf 🏄" skill tag and the word "surf" meet.
pub fn value_key(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || "-'&+/.".contains(*c))
        .collect::<String>()
        .to_lowercase()
        .split_whitespace()
        // One spelling, so "gray t-shirt" finds "grey t-shirt": analyzers write both.
        .map(|word| match word {
            "grey" => "gray",
            "greyish" => "grayish",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_string()
}

/// How strongly a search asks for a trait.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Strength {
    /// Stated as a requirement ("must have", "a man"). Counts most.
    Must,
    /// Described or implied ("small nose", "edgy"). Ranks.
    #[default]
    Prefer,
    /// Negated ("no tattoos", "not too tall"). Counts against a talent who has it.
    Avoid,
}

impl Strength {
    pub fn weight(self) -> f64 {
        match self {
            Strength::Must => 1.0,
            Strength::Prefer => 0.6,
            Strength::Avoid => 1.0,
        }
    }
}

/// One thing a search asks for, in registry terms.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraitRequirement {
    pub facet: String,
    pub value: String,
    #[serde(default)]
    pub strength: Strength,
    /// Requirements sharing a group are alternatives: a bald head is `hair.length: shaved` or
    /// `hair.style: bald`, and either one meets it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

impl TraitRequirement {
    pub fn normalized(mut self) -> Option<Self> {
        self.facet = facet_key(&self.facet);
        self.value = value_key(&self.value);

        // Avoiding a value that already means absence is a double negative: "no visible tattoos"
        // read as avoid "none visible" would penalize exactly the talents asked for. Wanting the
        // absence is what was meant; avoiding "no" means wanting "yes" gone, so flip it.
        if self.strength == Strength::Avoid {
            match self.value.as_str() {
                "none" | "none visible" | "no visible" => self.strength = Strength::Prefer,
                "no" => {
                    self.value = "yes".into();
                }
                _ => {}
            }
        }

        self.group = self
            .group
            .map(|g| g.trim().to_lowercase())
            .filter(|g| !g.is_empty());

        (!self.facet.is_empty() && !self.value.is_empty()).then_some(self)
    }

    pub fn label(&self) -> String {
        label(&self.facet, &self.value)
    }
}

/// How a facet and value read as words, for embedding and for display: `hair.length` +
/// `shaved` reads "hair length: shaved".
pub fn label(facet: &str, value: &str) -> String {
    format!("{}: {value}", facet.replace('.', " "))
}

/// A requirement matched to registry entries. An exact entry has similarity 1; a close one, such
/// as "shaved" for a request for "bald", counts in proportion to how close it is.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ResolvedRequirement {
    pub requirement: TraitRequirement,
    pub matches: Vec<RegistryMatch>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RegistryMatch {
    pub trait_id: i64,
    pub facet: String,
    pub value: String,
    pub similarity: f64,
}

impl ResolvedRequirement {
    pub fn trait_ids(&self) -> impl Iterator<Item = i64> + '_ {
        self.matches.iter().map(|m| m.trait_id)
    }
}

/// Below this, a trait is too unsure to include or exclude anyone on. It still ranks.
pub const FILTER_CONFIDENCE: f64 = 0.5;

/// What not holding a trait says about a talent, by facet.
///
/// Only what is recorded can rule a talent out. A missing value is "unknown", never "no": a
/// talent with no driver's licence on record may well have one, and is shown to be confirmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Absence {
    /// One value per person (hair length, eye colour, body size, country): holding a different
    /// value rules them out; holding none is unknown.
    OtherValueRulesOut,
    /// Read from photos (outfits, tattoo placement): when their photos were read and it was not
    /// seen, it is not there; without read photos it is unknown.
    UnseenRulesOut,
    /// Everything else (skills, languages, licences, experience): never recorded means unknown.
    Unknown,
}

pub fn absence(facet: &str) -> Absence {
    const ONE_VALUE: &[&str] = &[
        "hair.", "eye.", "face.", "facial.hair", "body.size", "height.", "age.", "gender",
        "tattoos", "piercings", "glasses", "location.", "ethnicity", "look.type", "looks.type",
        "skin.",
    ];
    const SEEN: &[&str] = &["wearing.", "tattoo.", "piercing."];

    if SEEN.iter().any(|prefix| facet.starts_with(prefix)) {
        Absence::UnseenRulesOut
    } else if ONE_VALUE.iter().any(|prefix| facet == prefix.trim_end_matches('.') || facet.starts_with(prefix)) {
        Absence::OtherValueRulesOut
    } else {
        Absence::Unknown
    }
}

/// What the request's named looks demand, in registry ids and facets.
///
/// A required look is met by holding one of its ids. A talent is left out only when their record
/// says they do not have it (see [`Absence`]); one with nothing recorded is shown, flagged to
/// confirm. A ruled-out look leaves out whoever has it, unless another source says they do not:
/// then they are shown with the disagreement flagged, so the caster decides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraitFilter {
    pub required: Vec<RequiredLook>,
    pub ruled_out: Vec<RequiredLook>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RequiredLook {
    /// How the look reads: "driver's licence", "hair length: long or hair length: very long".
    pub label: String,
    pub trait_ids: Vec<i64>,
    /// Every facet a way of having it lives in, to find who holds something else there.
    pub facets: Vec<String>,
}

impl RequiredLook {
    /// How absence is read for this look: the strictest rule among its facets.
    pub fn absence(&self) -> Absence {
        let rules: Vec<Absence> = self.facets.iter().map(|f| absence(f)).collect();

        if rules.contains(&Absence::UnseenRulesOut) {
            Absence::UnseenRulesOut
        } else if rules.contains(&Absence::OtherValueRulesOut) {
            Absence::OtherValueRulesOut
        } else {
            Absence::Unknown
        }
    }

    fn add(&mut self, resolved: &ResolvedRequirement) {
        self.trait_ids.extend(resolved.trait_ids());

        for facet in std::iter::once(&resolved.requirement.facet).chain(resolved.matches.iter().map(|m| &m.facet)) {
            if !self.facets.contains(facet) {
                self.facets.push(facet.clone());
            }
        }
    }

    fn of(resolved: &ResolvedRequirement) -> Self {
        let mut look = Self {
            label: resolved.requirement.label(),
            trait_ids: vec![],
            facets: vec![],
        };
        look.add(resolved);
        look
    }
}

impl TraitFilter {
    /// `enforced` says which facets a column filter already decides (gender, a recorded hair
    /// colour); those are left to the column, which covers talents not analyzed yet.
    pub fn from(requirements: &[ResolvedRequirement], enforced: impl Fn(&str) -> bool) -> Self {
        let mut required: Vec<(Option<String>, RequiredLook)> = Vec::new();
        let mut ruled_out: Vec<RequiredLook> = Vec::new();

        // A group is one wish: when a column decides any way of having it ("white skin" is the
        // ethnicity column, or look.type white), the column decides the whole wish.
        let decided: Vec<&String> = requirements
            .iter()
            .filter(|r| enforced(&r.requirement.facet))
            .filter_map(|r| r.requirement.group.as_ref())
            .collect();

        for resolved in requirements {
            let requirement = &resolved.requirement;

            if enforced(&requirement.facet)
                || requirement.group.as_ref().is_some_and(|g| decided.contains(&g))
            {
                continue;
            }

            match requirement.strength {
                Strength::Prefer => {}
                Strength::Avoid => ruled_out.push(RequiredLook::of(resolved)),
                Strength::Must => {
                    let grouped = requirement.group.as_ref().and_then(|group| {
                        required
                            .iter_mut()
                            .find(|(g, _)| g.as_ref() == Some(group))
                    });

                    match grouped {
                        Some((_, look)) => {
                            look.label.push_str(" or ");
                            look.label.push_str(&requirement.label());
                            look.add(resolved);
                        }
                        None => required.push((requirement.group.clone(), RequiredLook::of(resolved))),
                    }
                }
            }
        }

        Self {
            required: required.into_iter().map(|(_, look)| look).collect(),
            ruled_out,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.required.is_empty() && self.ruled_out.is_empty()
    }

    /// Required looks no talent has on record yet: everyone shown for them is still to confirm.
    pub fn unknown(&self) -> Vec<String> {
        self.required
            .iter()
            .filter(|look| look.trait_ids.is_empty())
            .map(|look| look.label.clone())
            .collect()
    }
}

/// A trait a candidate talent holds, as stored.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldTrait {
    pub trait_id: i64,
    pub confidence: f64,
    pub self_reported: bool,
    pub section: String,
    /// What the analyzer saw or read, such as "sunglasses worn in photo 5".
    pub evidence: Option<String>,
}

/// What a candidate scored on traits, and why.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TraitScore {
    /// About -1..1: the weighted share of the request the talent meets, less what they hold
    /// that the request avoids.
    pub score: f64,
    /// Human-readable reasons, best first: "face nose: small (photo, 0.8)".
    pub matched: Vec<String>,
    pub avoided: Vec<String>,
    /// Required looks this talent has nothing recorded for: shown, to confirm with them.
    pub unconfirmed: Vec<String>,
    /// Ruled-out looks one source says they have and another says they do not.
    pub conflicts: Vec<String>,
}

/// Score one talent's traits against a resolved request.
///
/// Each requirement takes the talent's best match among its registry entries: similarity to the
/// requested value times the talent's confidence in the trait. A requirement the talent has no
/// trait for scores zero, so a missing trait is neutral rather than a penalty.
pub fn score_traits(requirements: &[ResolvedRequirement], held: &[HeldTrait]) -> TraitScore {
    let positive_weight: f64 = requirements
        .iter()
        .filter(|r| r.requirement.strength != Strength::Avoid)
        .map(|r| r.requirement.strength.weight())
        .sum();

    if requirements.is_empty() {
        return TraitScore::default();
    }

    let held_by_id: HashMap<i64, &HeldTrait> = held.iter().map(|h| (h.trait_id, h)).collect();
    let mut gained = 0.0;
    let mut lost = 0.0;
    let mut matched = Vec::new();
    let mut avoided = Vec::new();

    for requirement in requirements {
        let best = requirement
            .matches
            .iter()
            .filter_map(|entry| {
                held_by_id
                    .get(&entry.trait_id)
                    .map(|h| (entry, h, entry.similarity * h.confidence))
            })
            .max_by(|a, b| a.2.total_cmp(&b.2));

        let Some((entry, held, strength)) = best else {
            continue;
        };

        // The evidence after " — " says where it was seen, so a caster can check it.
        let mut reason = format!(
            "{} ({}, {:.1})",
            label(&entry.facet, &entry.value),
            held.section,
            held.confidence
        );
        if let Some(evidence) = held.evidence.as_deref().filter(|e| !e.trim().is_empty()) {
            reason.push_str(" — ");
            reason.push_str(evidence.trim());
        }

        if requirement.requirement.strength == Strength::Avoid {
            lost += strength * requirement.requirement.strength.weight();
            avoided.push(reason);
        } else {
            gained += strength * requirement.requirement.strength.weight();
            matched.push(reason);
        }
    }

    let share = if positive_weight > 0.0 {
        gained / positive_weight
    } else {
        0.0
    };
    let penalty = lost / requirements.len().max(1) as f64;

    TraitScore {
        score: share - penalty,
        matched,
        avoided,
        ..TraitScore::default()
    }
}

/// The registry as the query parser sees it: each facet with its kind and its most common
/// values, so it can map a phrase onto values talents actually hold.
#[derive(Clone, Debug, Default, Serialize)]
pub struct TraitVocabulary {
    pub facets: Vec<FacetValues>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FacetValues {
    pub facet: String,
    pub kind: TraitKind,
    pub values: Vec<String>,
}

impl TraitVocabulary {
    pub fn is_empty(&self) -> bool {
        self.facets.is_empty()
    }

    /// One facet per line: `hair.length (appearance): long, short, shaved`.
    pub fn describe(&self) -> String {
        self.facets
            .iter()
            .map(|f| format!("{} ({}): {}", f.facet, f.kind.as_str(), f.values.join(", ")))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// One registry value, with how many talents hold it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RegistryEntry {
    pub id: i64,
    pub facet: String,
    pub value: String,
    pub held: i64,
}

/// Values of one facet that mean the same thing, as the consolidation pass judged them.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SynonymGroup {
    /// The value to keep: the clearest common spelling.
    pub keep: String,
    /// The values that mean the same as `keep` and fold into it.
    #[serde(default)]
    pub merge: Vec<String>,
}

/// One nose, judged on its own by comparing proportions (see the extractor's NOSE prompt).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct NoseReading {
    #[serde(default)]
    pub width: Option<String>,
    /// 1 very small to 5 very large; `None` when no photo showed the face well enough.
    #[serde(default, deserialize_with = "lenient_scale")]
    pub size: Option<u8>,
}

impl NoseReading {
    /// `face.nose.size` and `face.nose.width` traits. The ends of the scale are sure; one step
    /// in from the middle is only just so, and reads at lower confidence.
    pub fn traits(&self, evidence: &str) -> Vec<Trait> {
        let Some(size) = self.size else {
            return vec![];
        };

        let (value, confidence) = match size {
            1 => ("small", 0.9),
            2 => ("small", 0.6),
            3 => ("medium", 0.8),
            4 => ("large", 0.6),
            5 => ("large", 0.9),
            _ => return vec![],
        };

        let read = |facet: &str, value: &str| Trait {
            confidence,
            ..Trait::new(facet, value, TraitKind::Appearance, Section::Photos).evidence(evidence)
        };

        let mut traits = vec![read("face.nose.size", value)];

        if let Some(width) = self.width.as_deref() {
            if matches!(width, "narrow" | "average" | "wide") {
                traits.push(read("face.nose.width", width));
            }
        }

        traits
    }
}

/// A 1-5 score written as a number or a numeric string.
fn lenient_scale<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<u8>, D::Error> {
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;

    Ok(match value {
        Some(serde_json::Value::Number(n)) => n.as_f64().map(|n| n.round() as u8),
        Some(serde_json::Value::String(s)) => s.trim().parse::<f64>().ok().map(|n| n.round() as u8),
        _ => None,
    })
}

/// One body, judged on its own on a size scale (see the extractor's BODY prompt).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct BodyReading {
    /// 1 very slim to 5 plus size; `None` when no photo showed enough of the body.
    #[serde(default, deserialize_with = "lenient_scale")]
    pub size: Option<u8>,
    /// The photos it was judged from, for evidence.
    #[serde(default)]
    pub photos: Vec<serde_json::Value>,
}

impl BodyReading {
    /// A `body.size` trait. The ends of the scale are the clearest calls.
    pub fn traits(&self) -> Vec<Trait> {
        let (value, confidence) = match self.size {
            Some(1) => ("very slim", 0.9),
            Some(2) => ("slim", 0.7),
            Some(3) => ("average", 0.7),
            Some(4) => ("curvy", 0.8),
            Some(5) => ("plus size", 0.9),
            _ => return vec![],
        };

        let photos: Vec<String> = self
            .photos
            .iter()
            .filter_map(|p| p.as_u64().map(|n| n.to_string()).or_else(|| p.as_str().map(str::to_string)))
            .collect();
        let evidence = match photos.len() {
            0 => "body size judged from the photos".to_string(),
            1 => format!("body size judged in photo {}", photos[0]),
            _ => format!("body size judged in photos {}", photos.join(", ")),
        };

        vec![Trait {
            confidence,
            ..Trait::new("body.size", value, TraitKind::Appearance, Section::Photos).evidence(evidence)
        }]
    }
}
