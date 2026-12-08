use std::collections::HashMap;

use crate::discovery::entities::{
    Facets, HeldTrait, OnboardingSections, RegistryEntry, ResolvedRequirement, Trait,
    TraitRequirement, TraitVocabulary,
};

use super::contracts::TraitRepository;

/// A search without traits: the registry is empty and nobody holds anything. The default for a
/// search action not given a trait repository, so it ranks exactly as it did before traits.
#[derive(Clone, Copy, Default)]
pub struct NoTraits;

impl TraitRepository for NoTraits {
    async fn vocabulary(&self, _values_per_facet: usize) -> laravel::Result<TraitVocabulary> {
        Ok(TraitVocabulary::default())
    }

    async fn resolve(
        &self,
        _requirements: &[TraitRequirement],
    ) -> laravel::Result<Vec<ResolvedRequirement>> {
        Ok(vec![])
    }

    async fn holding_any(&self, _trait_ids: &[i64], _min: f64) -> laravel::Result<Vec<i64>> {
        Ok(vec![])
    }

    async fn holding_facets(&self, _f: &[String], _e: &[i64], _m: f64) -> laravel::Result<Vec<i64>> {
        Ok(vec![])
    }

    async fn photo_read(&self) -> laravel::Result<Vec<i64>> {
        Ok(vec![])
    }

    async fn holders(
        &self,
        _trait_ids: &[i64],
        _facets: &Facets,
        _limit: u64,
    ) -> laravel::Result<Vec<i64>> {
        Ok(vec![])
    }

    async fn held_by(
        &self,
        _talent_ids: &[i64],
        _trait_ids: &[i64],
    ) -> laravel::Result<HashMap<i64, Vec<HeldTrait>>> {
        Ok(HashMap::new())
    }

    async fn sources(
        &self,
        _ids: &[i64],
        _fresh: bool,
        _limit: u64,
    ) -> laravel::Result<Vec<(i64, OnboardingSections)>> {
        Ok(vec![])
    }

    async fn replace_traits(
        &self,
        _talent_id: i64,
        _traits: Vec<Trait>,
        _version: &str,
    ) -> laravel::Result<usize> {
        Ok(0)
    }

    async fn entries(&self, _min_values: usize) -> laravel::Result<Vec<RegistryEntry>> {
        Ok(vec![])
    }

    async fn merge(&self, _into: i64, _members: &[i64]) -> laravel::Result<()> {
        Ok(())
    }
}

/// A search without a photo reader: a reference photo is compared by look alone.
#[derive(Clone, Copy, Default)]
pub struct NoPhotoReader;

impl super::contracts::PhotoReader for NoPhotoReader {
    async fn read(&self, _data_url: &str, _vocabulary: &TraitVocabulary) -> laravel::Result<Vec<Trait>> {
        Ok(vec![])
    }
}
