use crate::modules::discovery::entities::{Facets, Intent, ScoredTalent, Weights, fuse};

use super::contracts::{Embedder, QueryParser, TalentRepository};

const CANDIDATES: u64 = 240;
const ADULT_FROM: i32 = 16;

pub struct SearchTalentsCommand {
    pub phrase: String,
    pub facets: Facets,
    pub weights: Weights,
    pub limit: usize,
}

pub struct SearchOutcome {
    pub intent: Intent,
    pub talents: Vec<ScoredTalent>,
    pub total: u64,
    pub eligible: u64,
}

pub struct SearchTalentsAction<R: TalentRepository, E: Embedder, P: QueryParser> {
    talents: R,
    embedder: E,
    parser: P,
}

impl<R: TalentRepository, E: Embedder, P: QueryParser> SearchTalentsAction<R, E, P> {
    pub fn new(talents: R, embedder: E, parser: P) -> Self {
        Self {
            talents,
            embedder,
            parser,
        }
    }

    pub async fn execute(&self, command: SearchTalentsCommand) -> laravel::Result<SearchOutcome> {
        let phrase = command.phrase.trim();

        let mut intent = if phrase.is_empty() {
            Intent::default()
        } else {
            self.parser.parse(phrase).await
        };

        if intent.age_min.is_none() && intent.age_max.is_none() && command.facets.ages.is_empty() {
            intent.age_min = Some(ADULT_FROM);
            intent.adults_by_default = true;
        }

        let total = self.talents.count().await?;
        let eligible = self
            .talents
            .count_matching(&intent, &command.facets)
            .await?;

        if intent.terms.trim().is_empty() {
            let candidates = self
                .talents
                .unranked(&intent, &command.facets, command.limit as u64)
                .await?;

            return Ok(SearchOutcome {
                talents: fuse(candidates, command.weights, command.limit),
                intent,
                total,
                eligible,
            });
        }

        let embedding = self
            .embedder
            .embed(vec![intent.terms.clone()])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::Error::msg("the embedder returned nothing"))?;

        let candidates = self
            .talents
            .candidates(
                &intent,
                &command.facets,
                &intent.terms,
                &embedding,
                CANDIDATES,
            )
            .await?;

        Ok(SearchOutcome {
            talents: fuse(candidates, command.weights, command.limit),
            intent,
            total,
            eligible,
        })
    }
}
