use chrono::{DateTime, Utc};
use portfolio_domain::DomainError;
use portfolio_domain::model::{Entity, Profile};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::clean;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProfileRequest {
    pub full_name: String,
    pub headline: String,
    pub tagline: String,
    pub bio: String,
    pub avatar_url: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub location: Option<String>,
    pub resume_url: Option<String>,
    pub comprehensive_resume_url: Option<String>,
    pub background_image_url: Option<String>,
}

impl TryFrom<ProfileRequest> for Profile {
    type Error = DomainError;

    fn try_from(p: ProfileRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            full_name: p.full_name.trim().to_owned(),
            headline: p.headline.trim().to_owned(),
            tagline: p.tagline,
            bio: p.bio,
            avatar_url: clean(p.avatar_url),
            email: clean(p.email),
            phone: clean(p.phone),
            location: clean(p.location),
            resume_url: clean(p.resume_url),
            comprehensive_resume_url: clean(p.comprehensive_resume_url),
            background_image_url: clean(p.background_image_url),
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileResponse {
    pub full_name: String,
    pub headline: String,
    pub tagline: String,
    pub bio: String,
    pub avatar_url: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub location: Option<String>,
    pub resume_url: Option<String>,
    pub comprehensive_resume_url: Option<String>,
    pub background_image_url: Option<String>,
    pub updated_at: DateTime<Utc>,
}

impl From<Entity<Profile>> for ProfileResponse {
    fn from(e: Entity<Profile>) -> Self {
        let p = e.data;
        Self {
            full_name: p.full_name,
            headline: p.headline,
            tagline: p.tagline,
            bio: p.bio,
            avatar_url: p.avatar_url,
            email: p.email,
            phone: p.phone,
            location: p.location,
            resume_url: p.resume_url,
            comprehensive_resume_url: p.comprehensive_resume_url,
            background_image_url: p.background_image_url,
            updated_at: e.updated_at,
        }
    }
}
