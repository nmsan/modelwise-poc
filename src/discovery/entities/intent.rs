use serde::{Deserialize, Serialize};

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
    pub tattoos: Option<bool>,
    #[serde(default)]
    pub unmapped: Vec<String>,
    #[serde(default)]
    pub parsed: bool,
}

impl Intent {
    pub fn unparsed(phrase: &str) -> Self {
        Self {
            terms: phrase.to_string(),
            ..Self::default()
        }
    }

    pub fn has_hard_constraints(&self) -> bool {
        self.gender.is_some()
            || self.height_min.is_some()
            || self.height_max.is_some()
            || self.age_min.is_some()
            || self.age_max.is_some()
            || self.country.is_some()
            || self.tattoos.is_some()
    }
}
