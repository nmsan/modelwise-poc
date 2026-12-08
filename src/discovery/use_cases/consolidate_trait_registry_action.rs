use std::collections::BTreeMap;

use crate::discovery::entities::{RegistryEntry, value_key};

use super::contracts::{TraitExtractor, TraitRepository};

/// A merge the consolidation made, for the command's report.
#[derive(Debug)]
pub struct Merge {
    pub facet: String,
    pub kept: String,
    pub merged: Vec<String>,
}

/// Fold registry values that mean the same into one entry per meaning.
///
/// Analyzers are shown the registry and asked to reuse it, but talents analyzed at the same time,
/// or before a value existed, still spell one idea several ways. This pass asks the language model
/// which of each facet's values are synonyms, and merges only those. The others stay apart, so
/// "short" and "very short" never become one value.
pub struct ConsolidateTraitRegistryAction<T, X>
where
    T: TraitRepository,
    X: TraitExtractor,
{
    traits: T,
    extractor: X,
}

impl<T, X> ConsolidateTraitRegistryAction<T, X>
where
    T: TraitRepository,
    X: TraitExtractor,
{
    pub fn new(traits: T, extractor: X) -> Self {
        Self { traits, extractor }
    }

    pub async fn execute(&self) -> laravel::Result<Vec<Merge>> {
        let mut by_facet: BTreeMap<String, Vec<RegistryEntry>> = BTreeMap::new();

        for entry in self.traits.entries(2).await? {
            by_facet.entry(entry.facet.clone()).or_default().push(entry);
        }

        let mut merges = Vec::new();

        for (facet, entries) in by_facet {
            let values: Vec<String> = entries.iter().map(|e| e.value.clone()).collect();

            let groups = match self.extractor.synonyms(&facet, &values).await {
                Ok(groups) => groups,
                Err(error) => {
                    tracing::warn!(%error, %facet, "synonym grouping failed; facet left as is");
                    continue;
                }
            };

            let id_of = |value: &str| {
                let key = value_key(value);
                entries.iter().find(|e| e.value == key)
            };

            for group in groups {
                // Only values that are really in the registry; the model may echo others.
                let Some(kept) = id_of(&group.keep) else { continue };
                let members: Vec<&RegistryEntry> = group
                    .merge
                    .iter()
                    .filter_map(|value| id_of(value))
                    .filter(|entry| entry.id != kept.id)
                    .collect();

                if members.is_empty() {
                    continue;
                }

                let ids: Vec<i64> = members.iter().map(|e| e.id).collect();

                self.traits.merge(kept.id, &ids).await?;

                merges.push(Merge {
                    facet: facet.clone(),
                    kept: kept.value.clone(),
                    merged: members.iter().map(|e| e.value.clone()).collect(),
                });
            }
        }

        Ok(merges)
    }
}
