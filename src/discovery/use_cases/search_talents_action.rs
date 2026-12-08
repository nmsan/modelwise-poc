use std::collections::{HashMap, HashSet};

use laravel::task;

use crate::discovery::entities::{
    Absence, FILTER_CONFIDENCE, Facets, Intent, Section, Trait, ResolvedRequirement, ScoredTalent, Strength, TraitFilter,
    TraitScore, Vocabulary, Weights, fuse, fuse_with_traits, score_traits, value_key,
};

use super::contracts::{
    Embedder, PhotoEmbedder, PhotoReader, QueryParser, TalentRepository, TraitRepository,
};
use super::no_traits::{NoPhotoReader, NoTraits};

const CANDIDATES: u64 = 240;
const ADULT_FROM: i32 = 16;
/// Values per facet shown to the parser. Enough to map onto, short enough to keep the prompt small.
const REGISTRY_VALUES_PER_FACET: usize = 25;

pub struct SearchTalentsCommand {
    pub phrase: String,
    pub facets: Facets,
    pub weights: Weights,
    pub limit: usize,
    /// A reference photo as a `data:image/...;base64,...` URL: talents who look like it rank
    /// first. With a phrase too, the phrase decides and the photo fills in the rest.
    pub photo: Option<String>,
}

pub struct SearchOutcome {
    pub intent: Intent,
    pub talents: Vec<ScoredTalent>,
    pub total: u64,
    pub eligible: u64,
    /// The request's traits, each with the registry entries it matched.
    pub requirements: Vec<ResolvedRequirement>,
    /// Looks the request requires that no analyzed talent has. Any of these means no results.
    pub unknown_looks: Vec<String>,
    /// What the reference photo was read as, for showing the caster.
    pub pictured: Vec<String>,
}

pub struct SearchTalentsAction<R, E, F, P, T = NoTraits, V = NoPhotoReader>
where
    R: TalentRepository,
    E: Embedder,
    F: PhotoEmbedder,
    P: QueryParser,
    T: TraitRepository,
    V: PhotoReader,
{
    talents: R,
    embedder: E,
    photos: F,
    parser: P,
    traits: T,
    reader: V,
}

impl<R, E, F, P> SearchTalentsAction<R, E, F, P>
where
    R: TalentRepository,
    E: Embedder,
    F: PhotoEmbedder,
    P: QueryParser,
{
    pub fn new(talents: R, embedder: E, photos: F, parser: P) -> Self {
        Self {
            talents,
            embedder,
            photos,
            parser,
            traits: NoTraits,
            reader: NoPhotoReader,
        }
    }
}

impl<R, E, F, P, T, V> SearchTalentsAction<R, E, F, P, T, V>
where
    R: TalentRepository,
    E: Embedder,
    F: PhotoEmbedder,
    P: QueryParser,
    T: TraitRepository,
    V: PhotoReader,
{
    /// Rank on traits too: the registry is shown to the parser, and candidates are scored on the
    /// traits they hold.
    pub fn with_traits<U: TraitRepository>(
        self,
        traits: U,
    ) -> SearchTalentsAction<R, E, F, P, U, V> {
        SearchTalentsAction {
            talents: self.talents,
            embedder: self.embedder,
            photos: self.photos,
            parser: self.parser,
            traits,
            reader: self.reader,
        }
    }

    /// Read reference photos into traits, so a photo search ranks on what it shows and not only
    /// on how close its photo vector is.
    pub fn with_photo_reader<W: PhotoReader>(
        self,
        reader: W,
    ) -> SearchTalentsAction<R, E, F, P, T, W> {
        SearchTalentsAction {
            talents: self.talents,
            embedder: self.embedder,
            photos: self.photos,
            parser: self.parser,
            traits: self.traits,
            reader,
        }
    }

    pub async fn execute(&self, command: SearchTalentsCommand) -> laravel::Result<SearchOutcome> {
        let phrase = command.phrase.trim();
        let photo = command
            .photo
            .as_deref()
            .map(str::trim)
            .filter(|photo| !photo.is_empty());

        // A vocabulary that can't be read only costs the parser its hints; parse without it.
        let mut vocabulary = Vocabulary::default();

        if !phrase.is_empty() || photo.is_some() {
            vocabulary = self.talents.vocabulary().await.unwrap_or_else(|error| {
                tracing::warn!(%error, "vocabulary unavailable; parsing without it");
                Vocabulary::default()
            });

            vocabulary.traits = self
                .traits
                .vocabulary(REGISTRY_VALUES_PER_FACET)
                .await
                .unwrap_or_else(|error| {
                    tracing::warn!(%error, "trait registry unavailable; parsing without it");
                    Default::default()
                });
        }

        // The phrase and the photo are read at the same time: each takes seconds.
        let (parsed, looked) = task::join!(
            async {
                if phrase.is_empty() {
                    None
                } else {
                    Some(self.parser.parse(phrase, &vocabulary).await)
                }
            },
            async {
                match photo {
                    Some(photo) => Some(self.look_at(photo, &vocabulary).await),
                    None => None,
                }
            },
        );

        let (pictured, image_vector) = match looked {
            Some(looked) => looked?,
            None => (vec![], None),
        };

        let mut intent = match parsed {
            Some(mut intent) => {
                intent.as_asked(phrase);
                intent.prefer_pictured(&pictured);
                intent
            }
            None if photo.is_some() => Intent::from_photo(&pictured),
            None => Intent::default(),
        };

        // With a reference photo, how talents look is most of the request.
        if photo.is_some() {
            intent.look = crate::discovery::entities::Look::High;
        }

        // What the photo was read as is what it asks for: the requirements it added.
        let mut shown = HashSet::new();
        let pictured: Vec<String> = pictured
            .iter()
            .filter(|t| {
                intent.traits.iter().any(|r| r.facet == t.facet && r.value == t.value)
            })
            .map(|t| crate::discovery::entities::label(&t.facet, &t.value))
            .filter(|label| shown.insert(label.clone()))
            .collect();

        if intent.age_min.is_none() && intent.age_max.is_none() && command.facets.ages.is_empty() {
            intent.age_min = Some(ADULT_FROM);
            intent.adults_by_default = true;
        }

        // Resolve the request's traits first: whether a colour is in the registry decides whether
        // it still filters on the recorded column.
        if command.weights.traits > 0.0 {
            intent.release_grouped_colours();
            intent.release_sparse_columns();
            intent.colours_as_traits();
        }

        let requirements = self.resolve_traits(&intent, command.weights).await;

        // A colour the column records (black, blue) keeps filtering on the column, which covers
        // every talent. One it can't record (strawberry blonde, stored as "other") is left to the
        // trait filter instead.
        intent.soften_colours(|facet, value| {
            let value = value_key(value);
            let column = match facet {
                "hair.color" => &vocabulary.hair_colors,
                _ => &vocabulary.eye_colors,
            };

            if column.iter().any(|recorded| value_key(recorded) == value) {
                return false;
            }

            requirements.iter().any(|r| {
                r.requirement.facet == facet
                    && !r.matches.is_empty()
                    && (r.requirement.value == value || r.matches.iter().any(|m| m.value == value))
            })
        });

        let filter = TraitFilter::from(&requirements, |facet| intent.column_decides(facet));
        let unknown_looks = filter.unknown();
        let (facets, flags) = self.narrowed(&command.facets, &filter).await?;

        let total = self.talents.count().await?;

        // Nobody has every named look: an empty result, never the nearest misses.
        if facets.only.as_ref().is_some_and(Vec::is_empty) {
            return Ok(SearchOutcome {
                intent,
                talents: vec![],
                total,
                eligible: 0,
                requirements,
                unknown_looks,
                pictured,
            });
        }

        let eligible = self.talents.count_matching(&intent, &facets).await?;

        if intent.terms.trim().is_empty() {
            let candidates = self
                .talents
                .unranked(&intent, &facets, command.limit as u64)
                .await?;

            return Ok(SearchOutcome {
                talents: fuse(candidates, command.weights, command.limit),
                intent,
                total,
                eligible,
                requirements,
                unknown_looks,
                pictured,
            });
        }

        let weights = command.weights.with_photo_factor(intent.look.photo_factor());

        // A reference photo is compared as itself; a phrase, as what its photo would show.
        let (embedded, photo_embedding) = task::join!(
            self.embedder.embed(vec![intent.meaning_query().to_string()]),
            async {
                match image_vector {
                    Some(vector) if weights.photo > 0.0 => Some(vector),
                    _ => self.photo_query(intent.photo_query(), weights).await,
                }
            },
        );

        let wanted: Vec<i64> = requirements
            .iter()
            .filter(|r| r.requirement.strength != Strength::Avoid)
            .flat_map(ResolvedRequirement::trait_ids)
            .collect();

        // Talents holding what was asked join the pool even when their text and photo are far
        // from the phrase. A failure here only narrows the pool.
        let holders = if wanted.is_empty() {
            vec![]
        } else {
            self.traits
                .holders(&wanted, &facets, CANDIDATES / 2)
                .await
                .unwrap_or_else(|error| {
                    tracing::warn!(%error, "trait holders unavailable");
                    vec![]
                })
        };

        let embedding = embedded?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::Error::msg("the embedder returned nothing"))?;

        let candidates = self
            .talents
            .candidates(
                &intent,
                &facets,
                &intent.keyword_query(),
                &embedding,
                photo_embedding.as_deref(),
                &holders,
                CANDIDATES,
            )
            .await?;

        let mut scores = self.trait_scores(&requirements, &candidates).await;
        flags.mark(&candidates, &mut scores);

        Ok(SearchOutcome {
            talents: fuse_with_traits(
                candidates,
                weights,
                &intent.prefer,
                &scores,
                command.limit,
            ),
            intent,
            total,
            eligible,
            requirements,
            unknown_looks,
            pictured,
        })
    }

    /// A reference photo read into traits, and its vector in photo space. Either alone still
    /// searches; when neither works, the search fails rather than ignore the photo.
    async fn look_at(
        &self,
        photo: &str,
        vocabulary: &Vocabulary,
    ) -> laravel::Result<(Vec<Trait>, Option<Vec<f32>>)> {
        let (read, embedded) = task::join!(
            self.reader.read(photo, &vocabulary.traits),
            self.photos.embed_image(photo.to_string()),
        );

        let traits: Vec<Trait> = match read {
            Ok(traits) => traits
                .into_iter()
                .filter_map(|t| t.normalized(Section::Photos))
                .collect(),
            Err(error) => {
                tracing::warn!(%error, "reference photo could not be read into traits");
                vec![]
            }
        };

        let vector = embedded
            .map_err(|error| tracing::warn!(%error, "reference photo could not be embedded"))
            .ok();

        if traits.is_empty() && vector.is_none() {
            return Err(laravel::Error::msg("the reference photo could not be read"));
        }

        Ok((traits, vector))
    }

    /// The caster's facets, narrowed by the request's named looks, and who to flag.
    ///
    /// Only a record rules a talent out: a different value in a one-value facet, or photos that
    /// were read without showing it. Nothing on record keeps them in, flagged to confirm. A
    /// ruled-out look leaves out whoever has it, unless another source says they do not; those
    /// stay, flagged. A filter that can't be read fails the search: showing talents who
    /// contradict the request would be worse than an error.
    async fn narrowed(&self, facets: &Facets, filter: &TraitFilter) -> laravel::Result<(Facets, Flags)> {
        let mut facets = facets.clone();
        let mut except: HashSet<i64> = HashSet::new();
        let mut flags = Flags::default();
        let mut photo_read: Option<HashSet<i64>> = None;

        for look in &filter.required {
            let held: HashSet<i64> = self
                .traits
                .holding_any(&look.trait_ids, FILTER_CONFIDENCE)
                .await?
                .into_iter()
                .collect();

            let ruled_out: Vec<i64> = match look.absence() {
                Absence::Unknown => vec![],
                Absence::OtherValueRulesOut => self
                    .traits
                    .holding_facets(&look.facets, &look.trait_ids, FILTER_CONFIDENCE)
                    .await?
                    .into_iter()
                    .filter(|talent| !held.contains(talent))
                    .collect(),
                Absence::UnseenRulesOut => {
                    if photo_read.is_none() {
                        photo_read = Some(self.traits.photo_read().await?.into_iter().collect());
                    }
                    photo_read
                        .iter()
                        .flatten()
                        .filter(|talent| !held.contains(talent))
                        .copied()
                        .collect()
                }
            };

            except.extend(ruled_out);
            flags.required.push((look.label.clone(), held));
        }

        for look in &filter.ruled_out {
            let held: HashSet<i64> = self
                .traits
                .holding_any(&look.trait_ids, FILTER_CONFIDENCE)
                .await?
                .into_iter()
                .collect();
            // Holding another value in the same facet ("tattoos: no", stated) beside the ruled-out
            // one ("tattoos: yes", seen) is a disagreement for the caster, not a reason to hide.
            let disagree: HashSet<i64> = self
                .traits
                .holding_facets(&look.facets, &look.trait_ids, FILTER_CONFIDENCE)
                .await?
                .into_iter()
                .filter(|talent| held.contains(talent))
                .collect();

            except.extend(held.difference(&disagree).copied());
            flags.disagreements.push((look.label.clone(), disagree));
        }

        facets.except.extend(except);

        Ok((facets, flags))
    }

    /// The request's traits matched to the registry. Fails soft to none: traits add to the
    /// ranking, and a search without them still works.
    async fn resolve_traits(&self, intent: &Intent, weights: Weights) -> Vec<ResolvedRequirement> {
        if intent.traits.is_empty() || weights.traits <= 0.0 {
            return vec![];
        }

        self.traits
            .resolve(&intent.traits)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "trait requirements could not be resolved");
                vec![]
            })
    }

    async fn trait_scores(
        &self,
        requirements: &[ResolvedRequirement],
        candidates: &[crate::discovery::entities::Candidate],
    ) -> HashMap<i64, TraitScore> {
        let trait_ids: Vec<i64> = requirements
            .iter()
            .flat_map(ResolvedRequirement::trait_ids)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        if trait_ids.is_empty() || candidates.is_empty() {
            return HashMap::new();
        }

        let talent_ids: Vec<i64> = candidates.iter().map(|c| c.talent.id).collect();

        let held = self
            .traits
            .held_by(&talent_ids, &trait_ids)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "held traits unavailable; ranking without traits");
                HashMap::new()
            });

        // A requirement every candidate meets (a gender that is also a hard filter) tells no one
        // apart; counted, it would only dilute the requirements that do.
        let telling: Vec<ResolvedRequirement> = requirements
            .iter()
            .filter(|requirement| {
                let ids: HashSet<i64> = requirement.trait_ids().collect();

                !talent_ids.iter().all(|talent| {
                    held.get(talent)
                        .is_some_and(|traits| traits.iter().any(|t| ids.contains(&t.trait_id)))
                })
            })
            .cloned()
            .collect();
        let scored = if telling.is_empty() { requirements } else { &telling[..] };

        // Ranked on what tells talents apart; shown with everything they matched.
        held.into_iter()
            .map(|(talent_id, held)| {
                let mut score = score_traits(scored, &held);
                score.matched = score_traits(requirements, &held).matched;
                (talent_id, score)
            })
            .collect()
    }

    /// The query in photo space, or `None` when photos are weighted out.
    ///
    /// A failure here degrades the search to text only rather than failing it: the photo signal is
    /// an addition, and a caster would rather have text results than an error.
    async fn photo_query(&self, terms: &str, weights: Weights) -> Option<Vec<f32>> {
        if weights.photo <= 0.0 {
            return None;
        }

        match self.photos.embed_query(terms.to_string()).await {
            Ok(vector) => Some(vector),
            Err(error) => {
                tracing::warn!(%error, "photo query embedding failed; ranking on text only");
                None
            }
        }
    }
}

/// Who to flag among the talents shown, per named look.
#[derive(Default)]
struct Flags {
    /// Each required look and who holds it; anyone shown without it is to confirm.
    required: Vec<(String, HashSet<i64>)>,
    /// Each ruled-out look and who has it by one source but not by another.
    disagreements: Vec<(String, HashSet<i64>)>,
}

impl Flags {
    fn mark(&self, candidates: &[crate::discovery::entities::Candidate], scores: &mut HashMap<i64, TraitScore>) {
        for candidate in candidates {
            let id = candidate.talent.id;
            let unconfirmed: Vec<String> = self
                .required
                .iter()
                .filter(|(_, held)| !held.contains(&id))
                .map(|(label, _)| label.clone())
                .collect();
            let conflicts: Vec<String> = self
                .disagreements
                .iter()
                .filter(|(_, disagree)| disagree.contains(&id))
                .map(|(label, _)| label.clone())
                .collect();

            if unconfirmed.is_empty() && conflicts.is_empty() {
                continue;
            }

            let score = scores.entry(id).or_default();
            score.unconfirmed = unconfirmed;
            score.conflicts = conflicts;
        }
    }
}
