use crate::discovery::entities::TalentProfile;

use super::contracts::TalentRepository;

/// Opens one talent's full profile from a search result.
pub struct GetTalentProfileAction<R: TalentRepository> {
    talents: R,
}

impl<R: TalentRepository> GetTalentProfileAction<R> {
    pub fn new(talents: R) -> Self {
        Self { talents }
    }

    pub async fn execute(&self, id: i64) -> laravel::Result<Option<TalentProfile>> {
        self.talents.profile(id).await
    }
}
