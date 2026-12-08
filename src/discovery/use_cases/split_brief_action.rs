use crate::discovery::entities::BriefRole;

use super::contracts::BriefReader;

/// A brief this long is several emails pasted together; reading more costs and misleads.
pub const BRIEF_MAX_CHARS: usize = 40_000;

/// Splits a pasted casting brief into one search per role.
pub struct SplitBriefAction<R: BriefReader> {
    reader: R,
}

impl<R: BriefReader> SplitBriefAction<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }

    pub async fn execute(&self, brief: &str) -> laravel::Result<Vec<BriefRole>> {
        let brief = brief.trim();

        if brief.is_empty() {
            return Ok(vec![]);
        }

        let cut: String = brief.chars().take(BRIEF_MAX_CHARS).collect();

        Ok(BriefRole::tidy(self.reader.read(&cut).await?))
    }
}
