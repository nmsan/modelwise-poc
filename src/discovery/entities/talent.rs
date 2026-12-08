use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Talent {
    pub id: i64,
    pub name: String,
    pub gender: Option<String>,
    pub age: Option<i32>,
    pub height: Option<f64>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub hair_color: Option<String>,
    pub eye_color: Option<String>,
    pub tag_text: String,
    pub profile: String,
    pub profile_picture: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub talent: Talent,
    pub text_score: f64,
    pub distance: f64,
    /// Cosine distance between the query and the talent's photo, in the multimodal space.
    /// `None` when the talent has no embedded photo or the search ran without photos.
    pub photo_distance: Option<f64>,
}

impl Talent {
    pub fn recorded_attributes(&self) -> usize {
        usize::from(self.gender.is_some())
            + usize::from(self.age.is_some())
            + usize::from(self.height.is_some())
            + usize::from(self.country.is_some())
            + usize::from(self.city.is_some())
            + usize::from(self.hair_color.is_some())
            + usize::from(self.eye_color.is_some())
            + usize::from(self.profile_picture.is_some())
            + usize::from(!self.tag_text.is_empty())
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ScoredTalent {
    #[serde(flatten)]
    pub talent: Talent,
    pub match_percent: i32,
    pub text_part: f64,
    pub semantic_part: f64,
    pub photo_part: f64,
    pub preference_part: f64,
    pub completeness_part: f64,
    pub trait_part: f64,
    /// The requested traits this talent holds, as "face nose: small (photos, 0.8)".
    pub matched_traits: Vec<String>,
    /// Traits the request avoids that this talent holds.
    pub avoided_traits: Vec<String>,
    /// Required looks with nothing on record for this talent: confirm before booking.
    pub unconfirmed_traits: Vec<String>,
    /// Where what the talent stated and what their photos show disagree.
    pub conflicting_traits: Vec<String>,
    pub ranked: bool,
}
