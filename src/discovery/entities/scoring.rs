use std::collections::HashMap;

use super::intent::Preferences;
use super::talent::{Candidate, ScoredTalent};
use super::traits::TraitScore;

const FULLY_RECORDED: f64 = 9.0;

#[derive(Clone, Copy, Debug)]
pub struct Weights {
    pub text: f64,
    pub semantic: f64,
    /// How much what the photo shows counts. Zero turns photo search off entirely.
    pub photo: f64,
    /// How much meeting a soft preference on a recorded field counts, such as hair colour
    /// "none" for "bald".
    pub preference: f64,
    pub completeness: f64,
    /// How much meeting the request's traits counts: what onboarding and photo analysis read
    /// from each talent, matched against what the search asks for in the same terms.
    pub traits: f64,
}

impl Weights {
    /// Scale the photo weight by how much the request is about appearance.
    pub fn with_photo_factor(self, factor: f64) -> Self {
        Self {
            photo: self.photo * factor,
            ..self
        }
    }
}

impl Default for Weights {
    fn default() -> Self {
        Self {
            text: 1.0,
            semantic: 1.5,
            photo: 0.75,
            preference: 1.0,
            completeness: 0.4,
            traits: 3.0,
        }
    }
}

/// Photo similarity rescaled to 0..1 across the candidate set.
///
/// Text-to-image similarities sit in a narrow band (raw cosine rarely spans more than about 0.1),
/// so used raw they would add a near-constant and reorder nothing. Rescaling against the set gives
/// the best-looking photo 1 and the worst 0.
///
/// A talent with no embedded photo scores the set's mean, not zero. A missing photo is missing
/// evidence, not evidence of a poor match, and zero would sink 416 photo-less talents in every
/// search.
struct PhotoScale {
    min: f64,
    span: f64,
    neutral: f64,
}

impl PhotoScale {
    fn of(candidates: &[Candidate]) -> Option<Self> {
        let similarities: Vec<f64> = candidates
            .iter()
            .filter_map(|c| c.photo_distance)
            .map(|d| 1.0 - d)
            .collect();

        if similarities.is_empty() {
            return None;
        }

        let min = similarities.iter().copied().fold(f64::INFINITY, f64::min);
        let max = similarities.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let span = max - min;

        let rescaled = |s: f64| if span > 0.0 { (s - min) / span } else { 1.0 };
        let neutral =
            similarities.iter().map(|&s| rescaled(s)).sum::<f64>() / similarities.len() as f64;

        Some(Self { min, span, neutral })
    }

    fn score(&self, distance: Option<f64>) -> f64 {
        match distance {
            Some(d) if self.span > 0.0 => ((1.0 - d - self.min) / self.span).clamp(0.0, 1.0),
            Some(_) => 1.0,
            None => self.neutral,
        }
    }
}

/// Trait scores relative to the best in the candidate set, as keyword scores are: the talent who
/// meets the most of the request gets the full trait weight, and the rest a share of it. An
/// avoided trait keeps its negative score, on the same scale.
struct TraitScale {
    best: f64,
}

impl TraitScale {
    fn of(candidates: &[Candidate], traits: &HashMap<i64, TraitScore>) -> Self {
        let best = candidates
            .iter()
            .filter_map(|c| traits.get(&c.talent.id))
            .map(|t| t.score)
            .fold(0.0_f64, f64::max);

        Self { best }
    }

    fn score(&self, raw: f64) -> f64 {
        if self.best > 0.0 {
            (raw / self.best).clamp(-1.0, 1.0)
        } else {
            raw.clamp(-1.0, 0.0)
        }
    }
}

pub fn fuse(candidates: Vec<Candidate>, weights: Weights, limit: usize) -> Vec<ScoredTalent> {
    fuse_preferring(candidates, weights, &Preferences::default(), limit)
}

/// `fuse`, plus a boost for talents whose record meets the caster's soft preferences.
pub fn fuse_preferring(
    candidates: Vec<Candidate>,
    weights: Weights,
    prefer: &Preferences,
    limit: usize,
) -> Vec<ScoredTalent> {
    fuse_with_traits(candidates, weights, prefer, &HashMap::new(), limit)
}

/// `fuse_preferring`, plus each candidate's trait score, keyed by talent id. A candidate with no
/// entry scores zero on traits: not analyzed yet, or holding none of what was asked.
pub fn fuse_with_traits(
    candidates: Vec<Candidate>,
    weights: Weights,
    prefer: &Preferences,
    traits: &HashMap<i64, TraitScore>,
    limit: usize,
) -> Vec<ScoredTalent> {
    let ranked = candidates
        .iter()
        .any(|c| c.text_score > 0.0 || c.distance < 1.0 || c.photo_distance.is_some());
    let best_text = candidates
        .iter()
        .map(|c| c.text_score)
        .fold(0.0_f64, f64::max);
    let photos = PhotoScale::of(&candidates);
    let trait_scale = TraitScale::of(&candidates, traits);

    let mut scored: Vec<(Parts, Candidate)> = candidates
        .into_iter()
        .map(|candidate| {
            let semantic = (1.0 - candidate.distance).clamp(0.0, 1.0) * weights.semantic;
            let text = if best_text > 0.0 {
                candidate.text_score / best_text * weights.text
            } else {
                0.0
            };
            let photo = photos
                .as_ref()
                .map(|scale| scale.score(candidate.photo_distance) * weights.photo)
                .unwrap_or(0.0);
            let preference = prefer.met_by(
                candidate.talent.hair_color.as_deref(),
                candidate.talent.eye_color.as_deref(),
            ) * weights.preference;
            let trait_score = traits.get(&candidate.talent.id).cloned().unwrap_or_default();
            let trait_part = trait_scale.score(trait_score.score) * weights.traits;
            let completeness = if ranked {
                (candidate.talent.recorded_attributes() as f64 / FULLY_RECORDED).min(1.0)
                    * weights.completeness
            } else {
                0.0
            };

            (
                Parts {
                    total: text + semantic + photo + preference + completeness + trait_part,
                    text,
                    semantic,
                    photo,
                    preference,
                    completeness,
                    traits: trait_part,
                    matched: trait_score.matched,
                    avoided: trait_score.avoided,
                    unconfirmed: trait_score.unconfirmed,
                    conflicts: trait_score.conflicts,
                },
                candidate,
            )
        })
        .collect();

    scored.sort_by(|a, b| b.0.total.total_cmp(&a.0.total));
    scored.truncate(limit);

    let best = scored.first().map(|row| row.0.total).unwrap_or(0.0);

    scored
        .into_iter()
        .map(|(parts, candidate)| ScoredTalent {
            talent: candidate.talent,
            // 100 for the best shown, down to 0: never below, whatever counted against a talent.
            match_percent: if best > 0.0 {
                (parts.total / best * 100.0).round().clamp(0.0, 100.0) as i32
            } else {
                0
            },
            text_part: round(parts.text),
            semantic_part: round(parts.semantic),
            photo_part: round(parts.photo),
            preference_part: round(parts.preference),
            completeness_part: round(parts.completeness),
            trait_part: round(parts.traits),
            matched_traits: parts.matched,
            avoided_traits: parts.avoided,
            unconfirmed_traits: parts.unconfirmed,
            conflicting_traits: parts.conflicts,
            ranked,
        })
        .collect()
}

struct Parts {
    total: f64,
    text: f64,
    semantic: f64,
    photo: f64,
    preference: f64,
    completeness: f64,
    traits: f64,
    matched: Vec<String>,
    avoided: Vec<String>,
    unconfirmed: Vec<String>,
    conflicts: Vec<String>,
}

fn round(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}
