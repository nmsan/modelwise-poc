use serde::Serialize;

use super::talent::Talent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NameKind {
    Exact,
    Partial,
    Close,
}

impl NameKind {
    const EXACT_ABOVE: f64 = 0.99;
    const PARTIAL_ABOVE: f64 = 0.85;

    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= Self::EXACT_ABOVE => Self::Exact,
            s if s >= Self::PARTIAL_ABOVE => Self::Partial,
            _ => Self::Close,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct NameMatch {
    #[serde(flatten)]
    pub talent: Talent,
    pub kind: NameKind,
}
