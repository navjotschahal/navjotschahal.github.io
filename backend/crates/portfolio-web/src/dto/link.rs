use chrono::{DateTime, Utc};
use portfolio_domain::DomainError;
use portfolio_domain::model::{Entity, ProfileLink};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{clean, default_true};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LinkRequest {
    /// Display name, e.g. "Google Scholar".
    pub platform: String,
    pub url: String,
    /// Icon key, e.g. "github", "linkedin", "google-scholar", "orcid".
    pub icon: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub is_published: bool,
}

impl TryFrom<LinkRequest> for ProfileLink {
    type Error = DomainError;

    fn try_from(l: LinkRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            platform: l.platform.trim().to_owned(),
            url: l.url.trim().to_owned(),
            icon: clean(l.icon),
            sort_order: l.sort_order,
            is_published: l.is_published,
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LinkResponse {
    pub id: i64,
    pub platform: String,
    pub url: String,
    pub icon: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Entity<ProfileLink>> for LinkResponse {
    fn from(e: Entity<ProfileLink>) -> Self {
        let l = e.data;
        Self {
            id: e.id,
            platform: l.platform,
            url: l.url,
            icon: l.icon,
            sort_order: l.sort_order,
            is_published: l.is_published,
            created_at: e.created_at,
            updated_at: e.updated_at,
        }
    }
}
