use std::sync::Arc;

use chrono::{DateTime, Utc};
use portfolio_domain::DomainResult;
use portfolio_domain::model::{
    Document, Entity, Experience, Profile, ProfileLink, Project, Publication, Research, Visibility,
};

use crate::{ContentService, ProfileService};

/// Everything the public site shows, in one document. The frontend build bakes
/// this in, so the site still works if the backend is unreachable.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub generated_at: DateTime<Utc>,
    pub profile: Option<Entity<Profile>>,
    pub links: Vec<Entity<ProfileLink>>,
    pub research: Vec<Entity<Research>>,
    pub projects: Vec<Entity<Project>>,
    pub experience: Vec<Entity<Experience>>,
    pub publications: Vec<Entity<Publication>>,
    pub documents: Vec<Entity<Document>>,
}

#[derive(Debug)]
pub struct SnapshotService {
    pub(crate) profile: Arc<ProfileService>,
    pub(crate) links: Arc<ContentService<ProfileLink>>,
    pub(crate) research: Arc<ContentService<Research>>,
    pub(crate) projects: Arc<ContentService<Project>>,
    pub(crate) experience: Arc<ContentService<Experience>>,
    pub(crate) publications: Arc<ContentService<Publication>>,
    pub(crate) documents: Arc<ContentService<Document>>,
}

impl SnapshotService {
    /// Published content only.
    pub async fn build(&self) -> DomainResult<Snapshot> {
        let visible = Visibility::PublishedOnly;
        Ok(Snapshot {
            generated_at: Utc::now(),
            profile: self.profile.find().await?,
            links: self.links.list(visible).await?,
            research: self.research.list(visible).await?,
            projects: self.projects.list(visible).await?,
            experience: self.experience.list(visible).await?,
            publications: self.publications.list(visible).await?,
            documents: self.documents.list(visible).await?,
        })
    }
}
