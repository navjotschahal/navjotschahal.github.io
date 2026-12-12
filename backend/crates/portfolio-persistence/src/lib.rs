//! PostgreSQL adapters for the domain's repository ports.
//!
//! Every query is checked against the schema at compile time by SQLx's
//! `query!` macros, using a live database (`DATABASE_URL`) or the committed
//! offline metadata in `backend/.sqlx` (`SQLX_OFFLINE=true`).

mod config;
mod error;
mod pool;
mod repository;

pub use config::DatabaseConfig;
pub use pool::{MIGRATOR, connect, migrate};
pub use repository::{
    PgDocumentRepository, PgExperienceRepository, PgLinkRepository, PgMaintenanceRepository,
    PgProfileRepository, PgProjectRepository, PgPublicationRepository, PgResearchRepository,
    repositories,
};
pub use sqlx::PgPool;
