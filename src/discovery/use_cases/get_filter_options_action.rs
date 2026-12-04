use serde::Serialize;

use super::contracts::TalentRepository;

#[derive(Clone, Debug, Serialize)]
pub struct FilterOption {
    pub value: String,
    pub count: i64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct FilterOptions {
    pub countries: Vec<FilterOption>,
    pub hair_colours: Vec<FilterOption>,
}

pub struct GetFilterOptionsAction<R: TalentRepository> {
    talents: R,
}

impl<R: TalentRepository> GetFilterOptionsAction<R> {
    pub fn new(talents: R) -> Self {
        Self { talents }
    }

    pub async fn execute(&self) -> laravel::Result<FilterOptions> {
        self.talents.filter_options().await
    }
}
