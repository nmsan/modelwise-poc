use serde::Serialize;

use super::traits::TraitVocabulary;

/// The values actually recorded in the roster, most common first.
///
/// The parser maps what a caster means onto these, so "no hair", "bald" and "shaved head" all
/// land on the same stored value without a synonym list, and a new value is picked up as soon as
/// it is recorded.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Vocabulary {
    pub hair_colors: Vec<String>,
    pub eye_colors: Vec<String>,
    pub ethnicities: Vec<String>,
    /// The trait registry: every facet analysis has produced, with its common values.
    pub traits: TraitVocabulary,
}
