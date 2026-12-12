use std::sync::Arc;

use portfolio_domain::model::{Entity, Profile};
use portfolio_domain::repository::ProfileRepository;
use portfolio_domain::{DomainError, DomainResult};

/// The profile has a single row, always addressed as id 1.
pub const PROFILE_ID: i64 = 1;

pub struct ProfileService {
    repository: Arc<dyn ProfileRepository>,
}

impl std::fmt::Debug for ProfileService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProfileService").finish_non_exhaustive()
    }
}

impl ProfileService {
    pub fn new(repository: Arc<dyn ProfileRepository>) -> Self {
        Self { repository }
    }

    pub async fn find(&self) -> DomainResult<Option<Entity<Profile>>> {
        self.repository.find().await
    }

    pub async fn get(&self) -> DomainResult<Entity<Profile>> {
        self.find()
            .await?
            .ok_or_else(|| DomainError::not_found("profile", PROFILE_ID))
    }

    pub async fn save(&self, profile: Profile) -> DomainResult<Entity<Profile>> {
        profile.validate()?;
        let saved = self.repository.save(&profile).await?;
        tracing::info!(entity = "profile", "saved");
        Ok(saved)
    }
}
