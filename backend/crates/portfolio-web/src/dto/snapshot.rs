use chrono::{DateTime, Utc};
use portfolio_service::Snapshot;
use serde::Serialize;
use utoipa::ToSchema;

use super::{
    DocumentResponse, ExperienceResponse, LinkResponse, ProfileResponse, ProjectResponse,
    PublicationResponse, ResearchResponse,
};

/// All published content in one document, for the frontend build.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotResponse {
    pub generated_at: DateTime<Utc>,
    pub profile: Option<ProfileResponse>,
    pub links: Vec<LinkResponse>,
    pub research: Vec<ResearchResponse>,
    pub projects: Vec<ProjectResponse>,
    pub experience: Vec<ExperienceResponse>,
    pub publications: Vec<PublicationResponse>,
    pub documents: Vec<DocumentResponse>,
}

fn convert<T, U: From<T>>(items: Vec<T>) -> Vec<U> {
    items.into_iter().map(U::from).collect()
}

impl From<Snapshot> for SnapshotResponse {
    fn from(s: Snapshot) -> Self {
        Self {
            generated_at: s.generated_at,
            profile: s.profile.map(ProfileResponse::from),
            links: convert(s.links),
            research: convert(s.research),
            projects: convert(s.projects),
            experience: convert(s.experience),
            publications: convert(s.publications),
            documents: convert(s.documents),
        }
    }
}
