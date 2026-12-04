use laravel::model::{Changes, model};
use laravel::search::Searchable;

#[model(searchable(embedding(dimensions = 1024)))]
pub struct Talent {
    pub id: i64,

    #[search]
    pub name: String,

    #[search(full_text)]
    pub profile: String,

    #[search]
    pub tag_text: String,

    #[search(filterable)]
    pub gender: Option<String>,

    #[search(filterable, sortable)]
    pub height: Option<f64>,

    #[search(filterable, sortable)]
    pub age: Option<i32>,

    #[search(text, filterable)]
    pub eye_color: Option<String>,

    #[search(text, filterable)]
    pub hair_color: Option<String>,

    #[search(text, filterable)]
    pub ethnicity: Option<String>,

    #[search(filterable)]
    pub country: Option<String>,

    #[search(filterable)]
    pub city: Option<String>,

    #[search(filterable)]
    pub tattoos: bool,

    #[search(filterable)]
    pub piercings: bool,

    pub chest: Option<f64>,
    pub waist: Option<f64>,
    pub hips: Option<f64>,
    pub shoe_size: Option<f64>,
    pub clothing_size_top: Option<String>,
    pub cup_size: Option<String>,
    pub profile_picture: Option<String>,
}

impl Searchable for Talent {
    fn embedding_input(&self) -> Option<String> {
        Some(format!("{}\n\n{}", self.profile, self.tag_text))
    }

    fn needs_reindex(&self, changes: &Changes<Self>) -> bool {
        changes.has(Talent::profile) || changes.has(Talent::tag_text)
    }
}
