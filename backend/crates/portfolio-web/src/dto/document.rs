use chrono::{DateTime, Utc};
use portfolio_domain::DomainError;
use portfolio_domain::model::{Document, Entity};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{api_enum, clean, default_true};

api_enum!(DocumentKind {
    ResearchStatement,
    TeachingStatement,
    DiversityStatement,
    Cv,
    Resume,
    CoverLetter,
    Other,
});

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentRequest {
    pub kind: DocumentKind,
    pub title: String,
    pub description: Option<String>,
    pub url: String,
    pub version_label: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub is_published: bool,
}

impl TryFrom<DocumentRequest> for Document {
    type Error = DomainError;

    fn try_from(d: DocumentRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            kind: d.kind.into(),
            title: d.title.trim().to_owned(),
            description: clean(d.description),
            url: d.url.trim().to_owned(),
            version_label: clean(d.version_label),
            sort_order: d.sort_order,
            is_published: d.is_published,
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DocumentResponse {
    pub id: i64,
    pub kind: DocumentKind,
    pub title: String,
    pub description: Option<String>,
    pub url: String,
    pub version_label: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Entity<Document>> for DocumentResponse {
    fn from(e: Entity<Document>) -> Self {
        let d = e.data;
        Self {
            id: e.id,
            kind: d.kind.into(),
            title: d.title,
            description: d.description,
            url: d.url,
            version_label: d.version_label,
            sort_order: d.sort_order,
            is_published: d.is_published,
            created_at: e.created_at,
            updated_at: e.updated_at,
        }
    }
}
