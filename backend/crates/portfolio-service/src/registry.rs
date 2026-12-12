use std::sync::Arc;

use portfolio_domain::model::{
    Document, Experience, ProfileLink, Project, Publication, Research,
};
use portfolio_domain::repository::{CrudRepository, MaintenanceRepository, ProfileRepository};

use crate::{ContentService, HealthService, ProfileService, SnapshotService};

/// Repository implementations to inject, one per port.
pub struct Repositories {
    pub profile: Arc<dyn ProfileRepository>,
    pub links: Arc<dyn CrudRepository<ProfileLink>>,
    pub research: Arc<dyn CrudRepository<Research>>,
    pub projects: Arc<dyn CrudRepository<Project>>,
    pub experience: Arc<dyn CrudRepository<Experience>>,
    pub publications: Arc<dyn CrudRepository<Publication>>,
    pub documents: Arc<dyn CrudRepository<Document>>,
    pub maintenance: Arc<dyn MaintenanceRepository>,
}

impl std::fmt::Debug for Repositories {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Repositories").finish_non_exhaustive()
    }
}

/// The application's service graph, built once at startup (the equivalent of
/// a Spring application context, wired by hand).
pub struct Services {
    pub profile: Arc<ProfileService>,
    pub links: Arc<ContentService<ProfileLink>>,
    pub research: Arc<ContentService<Research>>,
    pub projects: Arc<ContentService<Project>>,
    pub experience: Arc<ContentService<Experience>>,
    pub publications: Arc<ContentService<Publication>>,
    pub documents: Arc<ContentService<Document>>,
    pub snapshot: Arc<SnapshotService>,
    pub health: Arc<HealthService>,
    pub maintenance: Arc<dyn MaintenanceRepository>,
}

impl std::fmt::Debug for Services {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Services").finish_non_exhaustive()
    }
}

impl Services {
    pub fn new(repos: Repositories) -> Self {
        let profile = Arc::new(ProfileService::new(repos.profile));
        let links = Arc::new(ContentService::new(repos.links));
        let research = Arc::new(ContentService::new(repos.research));
        let projects = Arc::new(ContentService::new(repos.projects));
        let experience = Arc::new(ContentService::new(repos.experience));
        let publications = Arc::new(ContentService::new(repos.publications));
        let documents = Arc::new(ContentService::new(repos.documents));

        let snapshot = Arc::new(SnapshotService {
            profile: Arc::clone(&profile),
            links: Arc::clone(&links),
            research: Arc::clone(&research),
            projects: Arc::clone(&projects),
            experience: Arc::clone(&experience),
            publications: Arc::clone(&publications),
            documents: Arc::clone(&documents),
        });
        let health = Arc::new(HealthService::new(Arc::clone(&repos.maintenance)));

        Self {
            profile,
            links,
            research,
            projects,
            experience,
            publications,
            documents,
            snapshot,
            health,
            maintenance: repos.maintenance,
        }
    }
}
