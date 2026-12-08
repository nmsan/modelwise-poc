use std::collections::HashMap;

use crate::discovery::entities::{
    BriefRole,    Candidate, Facets, HeldTrait, Intent, LabelledPhoto, OnboardingSections, RegistryEntry,
    ResolvedRequirement, SynonymGroup, Talent, TalentProfile, Trait, TraitRequirement,
    TraitVocabulary, Vocabulary,
};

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
        photo_embedding: Option<&[f32]>,
        trait_holders: &[i64],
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

    fn profile(
        &self,
        id: i64,
    ) -> impl Future<Output = laravel::Result<Option<TalentProfile>>> + Send;

    /// The hair, eye and ethnicity values actually recorded, most common first.
    fn vocabulary(&self) -> impl Future<Output = laravel::Result<Vocabulary>> + Send;

    fn filter_options(&self) -> impl Future<Output = laravel::Result<FilterOptions>> + Send;
}

pub trait Embedder {
    fn embed(
        &self,
        texts: Vec<String>,
    ) -> impl Future<Output = laravel::Result<Vec<Vec<f32>>>> + Send;
}

/// Embeds a text query into the same space as the talents' photos, so the two compare directly.
pub trait PhotoEmbedder {
    fn embed_query(&self, text: String)
    -> impl Future<Output = laravel::Result<Vec<f32>>> + Send;

    /// A reference photo, as a `data:image/...;base64,...` URL, in the same space.
    fn embed_image(&self, data_url: String)
    -> impl Future<Output = laravel::Result<Vec<f32>>> + Send;
}

/// Reads one reference photo into appearance traits, the way talents' own photos are read.
pub trait PhotoReader {
    fn read(
        &self,
        data_url: &str,
        vocabulary: &TraitVocabulary,
    ) -> impl Future<Output = laravel::Result<Vec<Trait>>> + Send;
}

/// Splits a pasted casting brief into the roles it asks for.
pub trait BriefReader {
    fn read(&self, brief: &str) -> impl Future<Output = laravel::Result<Vec<BriefRole>>> + Send;
}

pub trait QueryParser {
    /// Split a phrase into constraints and per-engine queries, mapping what the caster means
    /// onto the values in `vocabulary`.
    fn parse(&self, phrase: &str, vocabulary: &Vocabulary)
    -> impl Future<Output = Intent> + Send;
}

/// The trait registry and the traits talents hold.
pub trait TraitRepository {
    /// Each facet in the registry with up to `values_per_facet` of its most held values.
    fn vocabulary(
        &self,
        values_per_facet: usize,
    ) -> impl Future<Output = laravel::Result<TraitVocabulary>> + Send;

    /// Match each requirement to registry entries: its exact value, and values close in meaning.
    fn resolve(
        &self,
        requirements: &[TraitRequirement],
    ) -> impl Future<Output = laravel::Result<Vec<ResolvedRequirement>>> + Send;

    /// Every talent holding any of `trait_ids` at `min_confidence` or above, for filtering.
    fn holding_any(
        &self,
        trait_ids: &[i64],
        min_confidence: f64,
    ) -> impl Future<Output = laravel::Result<Vec<i64>>> + Send;

    /// Every talent holding a value in any of `facets` other than `except_ids`, at `min_confidence`
    /// or above: who is on record with something else.
    fn holding_facets(
        &self,
        facets: &[String],
        except_ids: &[i64],
        min_confidence: f64,
    ) -> impl Future<Output = laravel::Result<Vec<i64>>> + Send;

    /// Every talent whose photos have been read into traits.
    fn photo_read(&self) -> impl Future<Output = laravel::Result<Vec<i64>>> + Send;

    /// Talents holding any of `trait_ids`, most confidently held first.
    fn holders(
        &self,
        trait_ids: &[i64],
        facets: &Facets,
        limit: u64,
    ) -> impl Future<Output = laravel::Result<Vec<i64>>> + Send;

    /// Which of `trait_ids` each of `talent_ids` holds.
    fn held_by(
        &self,
        talent_ids: &[i64],
        trait_ids: &[i64],
    ) -> impl Future<Output = laravel::Result<HashMap<i64, Vec<HeldTrait>>>> + Send;

    /// Talents whose onboarding is waiting to be analyzed (never, or with older prompts), or every
    /// talent when `fresh`.
    fn sources(
        &self,
        ids: &[i64],
        fresh: bool,
        limit: u64,
    ) -> impl Future<Output = laravel::Result<Vec<(i64, OnboardingSections)>>> + Send;

    /// Replace a talent's traits with `traits`, merging each into the registry: onto an existing
    /// entry when it means the same, as a new entry otherwise.
    fn replace_traits(
        &self,
        talent_id: i64,
        traits: Vec<Trait>,
        version: &str,
    ) -> impl Future<Output = laravel::Result<usize>> + Send;

    /// Every registry value in facets holding at least `min_values` values.
    fn entries(
        &self,
        min_values: usize,
    ) -> impl Future<Output = laravel::Result<Vec<RegistryEntry>>> + Send;

    /// Fold `members` into `into`: their talents move over, their values become aliases.
    fn merge(&self, into: i64, members: &[i64])
    -> impl Future<Output = laravel::Result<()>> + Send;
}

/// Reads the parts of onboarding that need judgement: free text and photos.
pub trait TraitExtractor {
    /// Step 6. Each field on its own, the "other" boxes interpreted rather than copied.
    fn characteristics(
        &self,
        characteristics: &serde_json::Map<String, serde_json::Value>,
        vocabulary: &TraitVocabulary,
    ) -> impl Future<Output = laravel::Result<Vec<Trait>>> + Send;

    /// Step 8. Tags and the free-text "other categories", read for meaning.
    fn professional(
        &self,
        sections: &OnboardingSections,
        vocabulary: &TraitVocabulary,
    ) -> impl Future<Output = laravel::Result<Vec<Trait>>> + Send;

    /// Which of one facet's values mean the same thing. Never groups values that differ
    /// ("short" and "very short").
    fn synonyms(
        &self,
        facet: &str,
        values: &[String],
    ) -> impl Future<Output = laravel::Result<Vec<SynonymGroup>>> + Send;

    /// Profile, portfolio, activity, tattoo and piercing photos, read together.
    fn photos(
        &self,
        photos: &[LabelledPhoto],
        vocabulary: &TraitVocabulary,
    ) -> impl Future<Output = laravel::Result<Vec<Trait>>> + Send;
}
