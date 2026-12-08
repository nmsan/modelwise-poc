use std::collections::{HashMap, HashSet};

use laravel::db;

use crate::discovery::entities::{
    FacetValues, Facets, HeldTrait, OnboardingSections, RegistryEntry, RegistryMatch,
    ResolvedRequirement, Trait, TraitKind, TraitRequirement, TraitVocabulary,
};
use crate::discovery::use_cases::contracts::TraitRepository;

/// What a requested value counts for when it is held under a sibling facet rather than the one
/// the parser named: "bald" asked as hair.length but recorded as hair.style.
const SIBLING_FACET: f64 = 0.8;
/// A value in the same facet that contains the asked one: "very long" for "long".
const NARROWER_VALUE: f64 = 0.9;

#[derive(Clone, Copy)]
pub struct PostgresTraitRepository;

#[derive(db::FromRow)]
struct FacetRow {
    facet: String,
    kind: String,
    #[db(json)]
    vals: Vec<String>,
}

#[derive(db::FromRow)]
struct MatchRow {
    id: i64,
    facet: String,
    value: String,
    similarity: f64,
}

#[derive(db::FromRow)]
struct EntryRow {
    id: i64,
    facet: String,
    value: String,
    held: i64,
}

#[derive(db::FromRow)]
struct HeldRow {
    talent_id: i64,
    trait_id: i64,
    confidence: f64,
    self_reported: bool,
    source: String,
    evidence: Option<String>,
}

#[derive(db::FromRow)]
struct SourceRow {
    talent_id: i64,
    #[db(json)]
    sections: OnboardingSections,
}

struct TraitRow {
    talent_id: i64,
    trait_id: i64,
    source: String,
    confidence: f64,
    evidence: Option<String>,
    self_reported: bool,
    analysis_version: String,
}

impl PostgresTraitRepository {
    /// Add any facets the registry doesn't have yet.
    async fn ensure_facets(&self, facets: &[(String, TraitKind)]) -> laravel::Result<()> {
        for (facet, kind) in facets {
            let kind = kind.as_str();

            db::query!(
                "INSERT INTO trait_facets (facet, kind) VALUES ({facet}, {kind})
                 ON CONFLICT (facet) DO NOTHING"
            )
            .insert()
            .await?;
        }

        Ok(())
    }

    /// The registry id for each (facet, value): the entry with that value or alias, or a new one.
    async fn registry_ids(
        &self,
        pairs: &[(String, String)],
    ) -> laravel::Result<HashMap<(String, String), i64>> {
        let mut ids = HashMap::new();

        for (facet, value) in pairs {
            let found: Option<i64> = db::query!(
                "SELECT id FROM trait_registry
                 WHERE facet = {facet} AND (value = {value} OR jsonb_exists(aliases, {value}))
                 ORDER BY (value = {value}) DESC LIMIT 1"
            )
            .scalar::<i64>()
            .await?;

            let id = match found {
                Some(id) => id,
                None => db::query!(
                    "INSERT INTO trait_registry (facet, value) VALUES ({facet}, {value})
                     ON CONFLICT (facet, value) DO UPDATE SET value = EXCLUDED.value
                     RETURNING id"
                )
                .insert_returning_id()
                .await?
                .ok_or_else(|| laravel::Error::msg("registry insert returned no id"))?,
            };

            ids.insert((facet.clone(), value.clone()), id);
        }

        Ok(ids)
    }
}

impl TraitRepository for PostgresTraitRepository {
    async fn vocabulary(&self, values_per_facet: usize) -> laravel::Result<TraitVocabulary> {
        let per_facet = values_per_facet as i64;

        let rows: Vec<FacetRow> = db::query!(
            "SELECT f.facet, f.kind,
                    COALESCE(json_agg(v.value ORDER BY v.held DESC, v.value)
                             FILTER (WHERE v.value IS NOT NULL), '[]'::json) AS vals
             FROM trait_facets f
             LEFT JOIN (
                 SELECT r.facet, r.value, count(t.talent_id) AS held,
                        row_number() OVER (PARTITION BY r.facet
                                           ORDER BY count(t.talent_id) DESC, r.value) AS rank
                 FROM trait_registry r
                 LEFT JOIN talent_traits t ON t.trait_id = r.id
                 GROUP BY r.id
             ) v ON v.facet = f.facet AND v.rank <= {per_facet}
             GROUP BY f.facet, f.kind
             ORDER BY f.facet"
        )
        .select_as()
        .await?;

        Ok(TraitVocabulary {
            facets: rows
                .into_iter()
                .map(|row| FacetValues {
                    facet: row.facet,
                    kind: TraitKind::parse(&row.kind),
                    values: row.vals,
                })
                .collect(),
        })
    }

    async fn resolve(
        &self,
        requirements: &[TraitRequirement],
    ) -> laravel::Result<Vec<ResolvedRequirement>> {
        let mut resolved = Vec::with_capacity(requirements.len());

        for requirement in requirements {
            let (facet, value) = (&requirement.facet, &requirement.value);
            // "hair" for hair.length, so hair.style can stand in when the value lives there.
            let root = facet.split('.').next().unwrap_or(facet).to_string();
            let sibling = format!("{root}.%");

            // The exact entry or alias first; otherwise the same value under a sibling facet.
            // Never "close" values by embedding: short labels like "short" and "long" embed
            // almost identically, so similarity would match opposites.
            // A narrower value in the same facet counts too: "very long" is long hair, "dark
            // brown" is brown. Whole words only, so "no" never matches "none".
            let within = format!("% {value} %");
            let matches: Vec<MatchRow> = db::query!(
                "SELECT id, facet, value,
                        CASE WHEN facet = {facet} AND value = {value} THEN 1.0
                             WHEN facet = {facet} AND jsonb_exists(aliases, {value}) THEN 1.0
                             WHEN facet = {facet} THEN {NARROWER_VALUE}
                             ELSE {SIBLING_FACET} END::float8
                          AS similarity
                 FROM trait_registry
                 WHERE ((value = {value} OR jsonb_exists(aliases, {value}))
                        AND (facet = {facet} OR facet = {root} OR facet LIKE {sibling}))
                    OR (facet = {facet} AND (' ' || value || ' ') LIKE {within})
                 ORDER BY similarity DESC"
            )
            .select_as()
            .await?;

            resolved.push(ResolvedRequirement {
                requirement: requirement.clone(),
                matches: matches
                    .into_iter()
                    .map(|row| RegistryMatch {
                        trait_id: row.id,
                        facet: row.facet,
                        value: row.value,
                        similarity: row.similarity,
                    })
                    .collect(),
            });
        }

        Ok(resolved)
    }

    async fn holding_any(&self, trait_ids: &[i64], min_confidence: f64) -> laravel::Result<Vec<i64>> {
        if trait_ids.is_empty() {
            return Ok(vec![]);
        }

        db::query!(
            "SELECT DISTINCT talent_id FROM talent_traits
             WHERE trait_id IN ({...trait_ids}) AND confidence >= {min_confidence}"
        )
        .select_as::<i64>()
        .await
    }

    async fn holding_facets(
        &self,
        facets: &[String],
        except_ids: &[i64],
        min_confidence: f64,
    ) -> laravel::Result<Vec<i64>> {
        if facets.is_empty() {
            return Ok(vec![]);
        }

        // An id that is never a registry id, so the NOT IN list is never empty.
        let mut except = except_ids.to_vec();
        except.push(-1);

        db::query!(
            "SELECT DISTINCT t.talent_id FROM talent_traits t
             JOIN trait_registry r ON r.id = t.trait_id
             WHERE r.facet IN ({...facets}) AND t.trait_id NOT IN ({...except})
               AND t.confidence >= {min_confidence}"
        )
        .select_as::<i64>()
        .await
    }

    async fn photo_read(&self) -> laravel::Result<Vec<i64>> {
        db::query!("SELECT DISTINCT talent_id FROM talent_traits WHERE source = 'photos'")
            .select_as::<i64>()
            .await
    }

    async fn holders(
        &self,
        trait_ids: &[i64],
        _facets: &Facets,
        limit: u64,
    ) -> laravel::Result<Vec<i64>> {
        if trait_ids.is_empty() {
            return Ok(vec![]);
        }

        let limit = limit as i64;

        db::query!(
            "SELECT talent_id FROM talent_traits
             WHERE trait_id IN ({...trait_ids})
             GROUP BY talent_id
             ORDER BY count(DISTINCT trait_id) DESC, sum(confidence) DESC
             LIMIT {limit}"
        )
        .select_as::<i64>()
        .await
    }

    async fn held_by(
        &self,
        talent_ids: &[i64],
        trait_ids: &[i64],
    ) -> laravel::Result<HashMap<i64, Vec<HeldTrait>>> {
        if talent_ids.is_empty() || trait_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let rows: Vec<HeldRow> = db::query!(
            "SELECT talent_id, trait_id, max(confidence)::float8 AS confidence,
                    bool_or(self_reported) AS self_reported,
                    (array_agg(source ORDER BY confidence DESC))[1] AS source,
                    (array_agg(evidence ORDER BY confidence DESC))[1] AS evidence
             FROM talent_traits
             WHERE talent_id IN ({...talent_ids}) AND trait_id IN ({...trait_ids})
             GROUP BY talent_id, trait_id"
        )
        .select_as()
        .await?;

        let mut held: HashMap<i64, Vec<HeldTrait>> = HashMap::new();

        for row in rows {
            held.entry(row.talent_id).or_default().push(HeldTrait {
                trait_id: row.trait_id,
                confidence: row.confidence,
                self_reported: row.self_reported,
                section: row.source,
                evidence: row.evidence,
            });
        }

        Ok(held)
    }

    async fn sources(
        &self,
        ids: &[i64],
        fresh: bool,
        limit: u64,
    ) -> laravel::Result<Vec<(i64, OnboardingSections)>> {
        let limit = limit as i64;
        // Read with older prompts counts as waiting too: a prompt change re-runs only the
        // talents it has not reached yet.
        let current = crate::discovery::use_cases::ANALYSIS_VERSION;

        let rows: Vec<SourceRow> = if ids.is_empty() {
            // A stable but shuffled order, so a trial of 50 is a spread of the roster rather
            // than its oldest accounts.
            db::query!(
                "SELECT talent_id, sections FROM talent_sources
                 WHERE {fresh} OR analyzed_at IS NULL
                    OR analysis_version IS DISTINCT FROM {current}
                 ORDER BY md5(talent_id::text)
                 LIMIT {limit}"
            )
            .select_as()
            .await?
        } else {
            db::query!(
                "SELECT talent_id, sections FROM talent_sources
                 WHERE talent_id IN ({...ids})
                   AND ({fresh} OR analyzed_at IS NULL OR analysis_version IS DISTINCT FROM {current})
                 ORDER BY talent_id
                 LIMIT {limit}"
            )
            .select_as()
            .await?
        };

        Ok(rows.into_iter().map(|r| (r.talent_id, r.sections)).collect())
    }

    async fn replace_traits(
        &self,
        talent_id: i64,
        traits: Vec<Trait>,
        version: &str,
    ) -> laravel::Result<usize> {
        // One row per (facet, value, section), the most confident reading kept.
        let mut best: HashMap<(String, String, String), Trait> = HashMap::new();

        for t in traits {
            let section = t.section.map(|s| s.as_str()).unwrap_or("unknown").to_string();
            let key = (t.facet.clone(), t.value.clone(), section);

            match best.get(&key) {
                Some(kept) if kept.confidence >= t.confidence => {}
                _ => {
                    best.insert(key, t);
                }
            }
        }

        let mut facet_kinds: Vec<(String, TraitKind)> = Vec::new();
        let mut seen = HashSet::new();

        for t in best.values() {
            if seen.insert(t.facet.clone()) {
                facet_kinds.push((t.facet.clone(), t.kind));
            }
        }

        self.ensure_facets(&facet_kinds).await?;

        let pairs: Vec<(String, String)> = best
            .values()
            .map(|t| (t.facet.clone(), t.value.clone()))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        let ids = self.registry_ids(&pairs).await?;

        // Two readings can land on one registry entry once merged; keep the more confident.
        let mut rows: HashMap<(i64, String), TraitRow> = HashMap::new();

        for ((_, _, source), t) in best {
            let trait_id = ids[&(t.facet.clone(), t.value.clone())];
            let self_reported = t.section.is_some_and(|s| s.self_reported());
            let row = TraitRow {
                talent_id,
                trait_id,
                source: source.clone(),
                confidence: t.confidence,
                evidence: t.evidence.clone(),
                self_reported,
                analysis_version: version.to_string(),
            };

            match rows.get(&(trait_id, source.clone())) {
                Some(kept) if kept.confidence >= row.confidence => {}
                _ => {
                    rows.insert((trait_id, source), row);
                }
            }
        }

        let rows: Vec<TraitRow> = rows.into_values().collect();
        let stored = rows.len();
        let version = version.to_string();

        db::transaction(async |tx| {
            db::query!(tx, "DELETE FROM talent_traits WHERE talent_id = {talent_id}")
                .delete()
                .await?;

            if !rows.is_empty() {
                db::query!(
                    tx,
                    "INSERT INTO talent_traits
                       (talent_id, trait_id, source, confidence, evidence, self_reported,
                        analysis_version)
                     VALUES {...rows(talent_id, trait_id, source, confidence, evidence,
                                     self_reported, analysis_version)}"
                )
                .insert()
                .await?;
            }

            db::query!(
                tx,
                "UPDATE talent_sources SET analyzed_at = now(), analysis_version = {version}
                 WHERE talent_id = {talent_id}"
            )
            .update()
            .await?;

            Ok(())
        })
        .await?;

        Ok(stored)
    }

    async fn entries(&self, min_values: usize) -> laravel::Result<Vec<RegistryEntry>> {
        let min_values = min_values as i64;

        let rows: Vec<EntryRow> = db::query!(
            "SELECT r.id, r.facet, r.value, count(t.talent_id)::bigint AS held
             FROM trait_registry r
             LEFT JOIN talent_traits t ON t.trait_id = r.id
             WHERE r.facet IN (SELECT facet FROM trait_registry GROUP BY facet
                               HAVING count(*) >= {min_values})
             GROUP BY r.id
             ORDER BY r.facet, held DESC, r.value"
        )
        .select_as()
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| RegistryEntry {
                id: row.id,
                facet: row.facet,
                value: row.value,
                held: row.held,
            })
            .collect())
    }

    async fn merge(&self, into: i64, members: &[i64]) -> laravel::Result<()> {
        let members: Vec<i64> = members.iter().copied().filter(|id| *id != into).collect();

        if members.is_empty() {
            return Ok(());
        }

        db::transaction(async |tx| {
            // A talent holding both keeps the more confident reading, under the kept entry.
            db::query!(
                tx,
                "INSERT INTO talent_traits
                   (talent_id, trait_id, source, confidence, evidence, self_reported,
                    analysis_version)
                 SELECT DISTINCT ON (talent_id, source)
                        talent_id, {into}, source, confidence, evidence, self_reported,
                        analysis_version
                 FROM talent_traits WHERE trait_id IN ({...members})
                 ORDER BY talent_id, source, confidence DESC
                 ON CONFLICT (talent_id, trait_id, source)
                 DO UPDATE SET confidence = GREATEST(talent_traits.confidence, EXCLUDED.confidence)"
            )
            .insert()
            .await?;

            db::query!(
                tx,
                "UPDATE trait_registry SET aliases = (
                    SELECT COALESCE(jsonb_agg(DISTINCT a), '[]'::jsonb) FROM (
                        SELECT jsonb_array_elements_text(aliases) AS a
                        FROM trait_registry WHERE id = {into} OR id IN ({...members})
                        UNION SELECT value FROM trait_registry WHERE id IN ({...members})
                    ) all_aliases
                 ) WHERE id = {into}"
            )
            .update()
            .await?;

            db::query!(tx, "DELETE FROM trait_registry WHERE id IN ({...members})")
                .delete()
                .await?;

            Ok(())
        })
        .await
    }
}
