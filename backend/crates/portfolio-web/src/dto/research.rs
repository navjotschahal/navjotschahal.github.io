use chrono::{DateTime, Utc};
use portfolio_domain::DomainError;
use portfolio_domain::model::{Entity, Research};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::media::{to_domain, to_dto};
use super::{MediaDto, clean, default_true};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResearchRequest {
    pub title: String,
    pub description: String,
    #[serde(rename = "abstract")]
    pub abstract_text: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub year: i32,
    pub venue: Option<String>,
    pub paper_url: Option<String>,
    pub code_url: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    pub badge: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub is_published: bool,
    #[serde(default)]
    pub media: Vec<MediaDto>,
}

impl TryFrom<ResearchRequest> for Research {
    type Error = DomainError;

    fn try_from(r: ResearchRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            title: r.title.trim().to_owned(),
            description: r.description,
            abstract_text: r.abstract_text,
            tags: r.tags,
            year: r.year,
            venue: clean(r.venue),
            paper_url: clean(r.paper_url),
            code_url: clean(r.code_url),
            authors: r.authors,
            badge: clean(r.badge),
            sort_order: r.sort_order,
            is_published: r.is_published,
            media: to_domain(r.media),
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResearchResponse {
    pub id: i64,
    pub title: String,
    pub description: String,
    #[serde(rename = "abstract")]
    pub abstract_text: String,
    pub tags: Vec<String>,
    pub year: i32,
    pub venue: Option<String>,
    pub paper_url: Option<String>,
    pub code_url: Option<String>,
    pub authors: Vec<String>,
    pub badge: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub media: Vec<MediaDto>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Entity<Research>> for ResearchResponse {
    fn from(e: Entity<Research>) -> Self {
        let r = e.data;
        Self {
            id: e.id,
            title: r.title,
            description: r.description,
            abstract_text: r.abstract_text,
            tags: r.tags,
            year: r.year,
            venue: r.venue,
            paper_url: r.paper_url,
            code_url: r.code_url,
            authors: r.authors,
            badge: r.badge,
            sort_order: r.sort_order,
            is_published: r.is_published,
            media: to_dto(r.media),
            created_at: e.created_at,
            updated_at: e.updated_at,
        }
    }
}
