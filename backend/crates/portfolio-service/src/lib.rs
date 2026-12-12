//! Application layer: use cases the web layer and CLI call. Services validate
//! input, enforce visibility and turn "missing" into `NotFound`; repositories
//! only store and load.

mod content;
mod health;
mod profile;
mod registry;
mod snapshot;

#[cfg(test)]
mod testing;

pub use content::ContentService;
pub use health::{HealthService, HealthStatus};
pub use profile::ProfileService;
pub use registry::{Repositories, Services};
pub use snapshot::{Snapshot, SnapshotService};
