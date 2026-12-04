use crate::modules::discovery::entities::{Candidate, Facets, Intent, Talent};
use crate::modules::discovery::use_cases::FilterOptions;
use crate::modules::discovery::use_cases::contracts::{Embedder, QueryParser, TalentRepository};

#[derive(Clone, Copy, Default)]
pub struct FakeEmbedder;

impl Embedder for FakeEmbedder {
    async fn embed(&self, texts: Vec<String>) -> laravel::Result<Vec<Vec<f32>>> {
        Ok(texts.iter().map(|_| vec![0.1; 1024]).collect())
    }
}

#[derive(Clone, Default)]
pub struct FakeQueryParser {
    pub intent: Intent,
}

impl QueryParser for FakeQueryParser {
    async fn parse(&self, _phrase: &str) -> Intent {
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
}

impl TalentRepository for FakeTalentRepository {
    async fn count(&self) -> laravel::Result<u64> {
        Ok(self.talents.len() as u64)
    }

    async fn count_matching(&self, _intent: &Intent, _facets: &Facets) -> laravel::Result<u64> {
        Ok(self.talents.len() as u64)
    }

    async fn candidates(
        &self,
        _intent: &Intent,
        _facets: &Facets,
        _terms: &str,
        _embedding: &[f32],
        limit: u64,
    ) -> laravel::Result<Vec<Candidate>> {
        Ok(self
            .talents
            .iter()
            .take(limit as usize)
            .enumerate()
            .map(|(n, talent)| Candidate {
                talent: talent.clone(),
                text_score: 1.0 - n as f64 * 0.1,
                distance: n as f64 * 0.1,
            })
            .collect())
    }

    async fn unranked(
        &self,
        _intent: &Intent,
        _facets: &Facets,
        limit: u64,
    ) -> laravel::Result<Vec<Candidate>> {
        Ok(self
            .talents
            .iter()
            .take(limit as usize)
            .map(|talent| Candidate {
                talent: talent.clone(),
                text_score: 0.0,
                distance: 1.0,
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

    async fn filter_options(&self) -> laravel::Result<FilterOptions> {
        Ok(FilterOptions::default())
    }
}
