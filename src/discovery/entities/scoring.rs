use super::talent::{Candidate, ScoredTalent};

#[derive(Clone, Copy, Debug)]
pub struct Weights {
    pub text: f64,
    pub semantic: f64,
}

impl Default for Weights {
    fn default() -> Self {
        Self {
            text: 1.0,
            semantic: 1.5,
        }
    }
}

pub fn fuse(candidates: Vec<Candidate>, weights: Weights, limit: usize) -> Vec<ScoredTalent> {
    let best_text = candidates
        .iter()
        .map(|c| c.text_score)
        .fold(0.0_f64, f64::max);

    let mut scored: Vec<(f64, f64, f64, Candidate)> = candidates
        .into_iter()
        .map(|candidate| {
            let semantic = (1.0 - candidate.distance).clamp(0.0, 1.0) * weights.semantic;
            let text = if best_text > 0.0 {
                candidate.text_score / best_text * weights.text
            } else {
                0.0
            };

            (text + semantic, text, semantic, candidate)
        })
        .collect();

    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.truncate(limit);

    let best = scored.first().map(|row| row.0).unwrap_or(0.0);

    scored
        .into_iter()
        .map(|(score, text, semantic, candidate)| ScoredTalent {
            talent: candidate.talent,
            match_percent: if best > 0.0 {
                (score / best * 100.0).round() as i32
            } else {
                0
            },
            text_part: round(text),
            semantic_part: round(semantic),
        })
        .collect()
}

fn round(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}
