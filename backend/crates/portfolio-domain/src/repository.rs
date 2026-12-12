//! Persistence ports. The domain declares what it needs; `portfolio-persistence`
//! provides PostgreSQL implementations, and tests can provide in-memory ones.

use async_trait::async_trait;

use crate::DomainResult;
use crate::model::{Content, Entity, Id, Profile, Visibility};

/// Generic repository for content types, in the style of Spring Data's
/// `CrudRepository`. Results are ordered by `sort_order`, then `id`.
#[async_trait]
pub trait CrudRepository<T: Content>: Send + Sync {
    async fn find_all(&self, visibility: Visibility) -> DomainResult<Vec<Entity<T>>>;

    async fn find_by_id(&self, id: Id, visibility: Visibility) -> DomainResult<Option<Entity<T>>>;

    async fn create(&self, data: &T) -> DomainResult<Entity<T>>;

    /// Replaces the record. Returns `None` if `id` does not exist.
    async fn update(&self, id: Id, data: &T) -> DomainResult<Option<Entity<T>>>;

    /// Returns `false` if `id` does not exist.
    async fn delete(&self, id: Id) -> DomainResult<bool>;
}

/// The single profile row.
#[async_trait]
pub trait ProfileRepository: Send + Sync {
    async fn find(&self) -> DomainResult<Option<Entity<Profile>>>;

    /// Creates or replaces the profile.
    async fn save(&self, profile: &Profile) -> DomainResult<Entity<Profile>>;
}

/// Operations on the store as a whole.
#[async_trait]
pub trait MaintenanceRepository: Send + Sync {
    /// Cheap connectivity check for readiness probes.
    async fn ping(&self) -> DomainResult<()>;

    /// Removes all content, profile and media rows. Used by full re-imports.
    async fn delete_all_content(&self) -> DomainResult<()>;
}
