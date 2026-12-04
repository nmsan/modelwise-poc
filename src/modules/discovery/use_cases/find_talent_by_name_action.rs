use crate::modules::discovery::entities::{
    NameKind, NameMatch, is_a_name, is_worth_showing, reads_like_name,
};

use super::contracts::TalentRepository;

pub struct NameLookup {
    pub matches: Vec<NameMatch>,
    pub is_name_query: bool,
    pub unknown_name: bool,
}

impl NameLookup {
    pub fn none() -> Self {
        Self {
            matches: vec![],
            is_name_query: false,
            unknown_name: false,
        }
    }
}

pub struct FindTalentByNameAction<R: TalentRepository> {
    talents: R,
}

impl<R: TalentRepository> FindTalentByNameAction<R> {
    pub fn new(talents: R) -> Self {
        Self { talents }
    }

    pub async fn execute(&self, phrase: &str) -> laravel::Result<NameLookup> {
        let needle = phrase.trim();

        if needle.is_empty() {
            return Ok(NameLookup::none());
        }

        if let Ok(id) = needle.parse::<i64>() {
            let found = self.talents.by_id(id).await?;

            return Ok(NameLookup {
                is_name_query: found.is_some(),
                unknown_name: found.is_none(),
                matches: found
                    .map(|talent| {
                        vec![NameMatch {
                            talent,
                            kind: NameKind::Exact,
                        }]
                    })
                    .unwrap_or_default(),
            });
        }

        let found = self.talents.by_name(&needle.to_lowercase(), 8).await?;
        let best = found.first().map(|(_, score)| *score).unwrap_or(0.0);

        let matches = found
            .into_iter()
            .filter(|(_, score)| is_worth_showing(needle, *score))
            .map(|(talent, score)| NameMatch {
                talent,
                kind: NameKind::from_score(score),
            })
            .collect::<Vec<_>>();

        Ok(NameLookup {
            is_name_query: is_a_name(needle, best),
            unknown_name: matches.is_empty() && reads_like_name(needle),
            matches,
        })
    }
}
