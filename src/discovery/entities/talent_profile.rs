use serde::Serialize;

use super::talent::Talent;

/// Everything recorded about one talent, for the profile a caster opens from a result.
///
/// `Talent` carries only what ranking and the result card need; the profile adds the
/// measurements, sizes and self-reported details that a search never shows.
#[derive(Clone, Debug, Serialize)]
pub struct TalentProfile {
    #[serde(flatten)]
    pub talent: Talent,
    pub ethnicity: Option<String>,
    pub tattoos: bool,
    pub piercings: bool,
    pub chest: Option<f64>,
    pub waist: Option<f64>,
    pub hips: Option<f64>,
    pub shoe_size: Option<f64>,
    pub clothing_size_top: Option<String>,
    pub cup_size: Option<String>,
    pub tags: Vec<String>,
}

impl TalentProfile {
    /// A profile with nothing recorded beyond what the talent itself carries.
    pub fn of(talent: Talent) -> Self {
        let tags = split_tags(&talent.tag_text);

        Self {
            talent,
            ethnicity: None,
            tattoos: false,
            piercings: false,
            chest: None,
            waist: None,
            hips: None,
            shoe_size: None,
            clothing_size_top: None,
            cup_size: None,
            tags,
        }
    }
}

/// `tag_text` is the tags joined with ", " in their display order.
pub fn split_tags(tag_text: &str) -> Vec<String> {
    tag_text
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .map(str::to_string)
        .collect()
}
