mod document;
mod experience;
mod link;
mod maintenance;
mod media;
mod profile;
mod project;
mod publication;
mod research;

use std::sync::Arc;

pub use document::PgDocumentRepository;
pub use experience::PgExperienceRepository;
pub use link::PgLinkRepository;
pub use maintenance::PgMaintenanceRepository;
use portfolio_service::Repositories;
pub use profile::PgProfileRepository;
pub use project::PgProjectRepository;
pub use publication::PgPublicationRepository;
pub use research::PgResearchRepository;
use sqlx::PgPool;

/// PostgreSQL implementations of every repository port, sharing one pool.
pub fn repositories(pool: &PgPool) -> Repositories {
    Repositories {
        profile: Arc::new(PgProfileRepository::new(pool.clone())),
        links: Arc::new(PgLinkRepository::new(pool.clone())),
        research: Arc::new(PgResearchRepository::new(pool.clone())),
        projects: Arc::new(PgProjectRepository::new(pool.clone())),
        experience: Arc::new(PgExperienceRepository::new(pool.clone())),
        publications: Arc::new(PgPublicationRepository::new(pool.clone())),
        documents: Arc::new(PgDocumentRepository::new(pool.clone())),
        maintenance: Arc::new(PgMaintenanceRepository::new(pool.clone())),
    }
}
