use crate::discovery::entities::{Candidate, Facets, Intent, Talent, TalentProfile, Vocabulary};
use crate::discovery::use_cases::FilterOptions;
use crate::discovery::use_cases::contracts::{
    Embedder, PhotoEmbedder, QueryParser, TalentRepository,
};

#[derive(Clone, Copy, Default)]
pub struct FakeEmbedder;

impl Embedder for FakeEmbedder {
    async fn embed(&self, texts: Vec<String>) -> laravel::Result<Vec<Vec<f32>>> {
        Ok(texts.iter().map(|_| vec![0.1; 1024]).collect())
    }
}

/// Answers every photo query with the same vector, or fails when told to.
#[derive(Clone, Copy, Default)]
pub struct FakePhotoEmbedder {
    pub fails: bool,
}

impl PhotoEmbedder for FakePhotoEmbedder {
    async fn embed_query(&self, _text: String) -> laravel::Result<Vec<f32>> {
        if self.fails {
            return Err(laravel::Error::msg("photo embedding unavailable"));
        }

        Ok(vec![0.2; 1024])
    }

    async fn embed_image(&self, _data_url: String) -> laravel::Result<Vec<f32>> {
        if self.fails {
            return Err(laravel::Error::msg("photo embedding unavailable"));
        }

        Ok(vec![0.3; 1024])
    }
}

/// Reads every reference photo as the same traits, or fails when told to.
#[derive(Clone, Default)]
pub struct FakePhotoReader {
    pub traits: Vec<crate::discovery::entities::Trait>,
    pub fails: bool,
}

impl crate::discovery::use_cases::contracts::PhotoReader for FakePhotoReader {
    async fn read(
        &self,
        _data_url: &str,
        _vocabulary: &crate::discovery::entities::TraitVocabulary,
    ) -> laravel::Result<Vec<crate::discovery::entities::Trait>> {
        if self.fails {
            return Err(laravel::Error::msg("photo reading unavailable"));
        }

        Ok(self.traits.clone())
    }
}

#[derive(Clone, Default)]
pub struct FakeQueryParser {
    pub intent: Intent,
}

impl QueryParser for FakeQueryParser {
    async fn parse(&self, _phrase: &str, _vocabulary: &Vocabulary) -> Intent {
        self.intent.clone()
    }
}

#[derive(Clone, Default)]
pub struct FakeTalentRepository {
    pub talents: Vec<Talent>,
}

impl FakeTalentRepository {
    pub fn with(talents: Vec<Talent>) -> Self {
        Self { talents }
    }

    /// The roster narrowed by the search's trait filter, as the real repository narrows it.
    fn visible<'a>(&'a self, facets: &'a Facets) -> impl Iterator<Item = &'a Talent> + 'a {
        self.talents.iter().filter(move |talent| {
            facets.only.as_ref().is_none_or(|only| only.contains(&talent.id))
                && !facets.except.contains(&talent.id)
        })
    }
}

impl TalentRepository for FakeTalentRepository {
    async fn count(&self) -> laravel::Result<u64> {
        Ok(self.talents.len() as u64)
    }

    async fn count_matching(&self, _intent: &Intent, facets: &Facets) -> laravel::Result<u64> {
        Ok(self.visible(facets).count() as u64)
    }

    async fn candidates(
        &self,
        _intent: &Intent,
        facets: &Facets,
        _terms: &str,
        _embedding: &[f32],
        photo_embedding: Option<&[f32]>,
        _trait_holders: &[i64],
        limit: u64,
    ) -> laravel::Result<Vec<Candidate>> {
        Ok(self
            .visible(facets)
            .take(limit as usize)
            .enumerate()
            .map(|(n, talent)| Candidate {
                talent: talent.clone(),
                text_score: 1.0 - n as f64 * 0.1,
                distance: n as f64 * 0.1,
                // Photos run against the text order, so tests can see the signal move things.
                photo_distance: photo_embedding
                    .filter(|_| talent.profile_picture.is_some())
                    .map(|_| 0.9 - n as f64 * 0.1),
            })
            .collect())
    }

    async fn unranked(
        &self,
        _intent: &Intent,
        facets: &Facets,
        limit: u64,
    ) -> laravel::Result<Vec<Candidate>> {
        Ok(self
            .visible(facets)
            .take(limit as usize)
            .map(|talent| Candidate {
                talent: talent.clone(),
                text_score: 0.0,
                distance: 1.0,
                photo_distance: None,
            })
            .collect())
    }

    async fn by_name(&self, needle: &str, _limit: u64) -> laravel::Result<Vec<(Talent, f64)>> {
        Ok(self
            .talents
            .iter()
            .filter(|talent| talent.name.to_lowercase().contains(needle))
            .map(|talent| {
                let score = if talent.name.to_lowercase() == needle {
                    1.0
                } else {
                    0.85
                };

                (talent.clone(), score)
            })
            .collect())
    }

    async fn by_id(&self, id: i64) -> laravel::Result<Option<Talent>> {
        Ok(self.talents.iter().find(|talent| talent.id == id).cloned())
    }

    async fn profile(&self, id: i64) -> laravel::Result<Option<TalentProfile>> {
        Ok(self
            .talents
            .iter()
            .find(|talent| talent.id == id)
            .cloned()
            .map(TalentProfile::of))
    }

    async fn vocabulary(&self) -> laravel::Result<Vocabulary> {
        Ok(Vocabulary::default())
    }

    async fn filter_options(&self) -> laravel::Result<FilterOptions> {
        Ok(FilterOptions::default())
    }
}
