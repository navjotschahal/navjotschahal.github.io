use chrono::{DateTime, Utc};
use portfolio_domain::DomainError;
use portfolio_domain::model::{Entity, Project};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::media::{to_domain, to_dto};
use super::{MediaDto, api_enum, clean, default_true};

api_enum!(ProjectStatus { Planned, InProgress, Completed, Archived });

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectRequest {
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub status: ProjectStatus,
    pub year: i32,
    pub github_url: Option<String>,
    pub live_url: Option<String>,
    pub report_url: Option<String>,
    #[serde(default)]
    pub highlights: Vec<String>,
    pub badge: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub is_published: bool,
    #[serde(default)]
    pub media: Vec<MediaDto>,
}

impl TryFrom<ProjectRequest> for Project {
    type Error = DomainError;

    fn try_from(p: ProjectRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            title: p.title.trim().to_owned(),
            description: p.description,
            tags: p.tags,
            status: p.status.into(),
            year: p.year,
            github_url: clean(p.github_url),
            live_url: clean(p.live_url),
            report_url: clean(p.report_url),
            highlights: p.highlights,
            badge: clean(p.badge),
            sort_order: p.sort_order,
            is_published: p.is_published,
            media: to_domain(p.media),
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProjectResponse {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub status: ProjectStatus,
    pub year: i32,
    pub github_url: Option<String>,
    pub live_url: Option<String>,
    pub report_url: Option<String>,
    pub highlights: Vec<String>,
    pub badge: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub media: Vec<MediaDto>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Entity<Project>> for ProjectResponse {
    fn from(e: Entity<Project>) -> Self {
        let p = e.data;
        Self {
            id: e.id,
            title: p.title,
            description: p.description,
            tags: p.tags,
            status: p.status.into(),
            year: p.year,
            github_url: p.github_url,
            live_url: p.live_url,
            report_url: p.report_url,
            highlights: p.highlights,
            badge: p.badge,
            sort_order: p.sort_order,
            is_published: p.is_published,
            media: to_dto(p.media),
            created_at: e.created_at,
            updated_at: e.updated_at,
        }
    }
}
