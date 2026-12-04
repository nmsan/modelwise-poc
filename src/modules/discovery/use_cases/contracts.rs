use crate::modules::discovery::entities::{Candidate, Facets, Intent, Talent};

use super::get_filter_options_action::FilterOptions;

pub trait TalentRepository {
    fn count(&self) -> impl Future<Output = laravel::Result<u64>> + Send;

    fn count_matching(
        &self,
        intent: &Intent,
        facets: &Facets,
    ) -> impl Future<Output = laravel::Result<u64>> + Send;

    fn candidates(
        &self,
        intent: &Intent,
        facets: &Facets,
        terms: &str,
        embedding: &[f32],
        limit: u64,
    ) -> impl Future<Output = laravel::Result<Vec<Candidate>>> + Send;

    fn unranked(
        &self,
        intent: &Intent,
        facets: &Facets,
        limit: u64,
    ) -> impl Future<Output = laravel::Result<Vec<Candidate>>> + Send;

    fn by_name(
        &self,
        needle: &str,
        limit: u64,
    ) -> impl Future<Output = laravel::Result<Vec<(Talent, f64)>>> + Send;

    fn by_id(&self, id: i64) -> impl Future<Output = laravel::Result<Option<Talent>>> + Send;

    fn filter_options(&self) -> impl Future<Output = laravel::Result<FilterOptions>> + Send;
}

pub trait Embedder {
    fn embed(
        &self,
        texts: Vec<String>,
    ) -> impl Future<Output = laravel::Result<Vec<Vec<f32>>>> + Send;
}

pub trait QueryParser {
    fn parse(&self, phrase: &str) -> impl Future<Output = Intent> + Send;
}
