use async_trait::async_trait;
use chrono::{DateTime, Utc};
use portfolio_domain::DomainResult;
use portfolio_domain::model::{Entity, Profile};
use portfolio_domain::repository::ProfileRepository;
use sqlx::PgPool;

use crate::error::db_error;

#[derive(Debug, Clone)]
pub struct PgProfileRepository {
    pool: PgPool,
}

impl PgProfileRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

struct ProfileRow {
    id: i16,
    full_name: String,
    headline: String,
    tagline: String,
    bio: String,
    avatar_url: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    location: Option<String>,
    resume_url: Option<String>,
    comprehensive_resume_url: Option<String>,
    background_image_url: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl ProfileRow {
    fn into_entity(self) -> Entity<Profile> {
        Entity {
            id: i64::from(self.id),
            created_at: self.created_at,
            updated_at: self.updated_at,
            data: Profile {
                full_name: self.full_name,
                headline: self.headline,
                tagline: self.tagline,
                bio: self.bio,
                avatar_url: self.avatar_url,
                email: self.email,
                phone: self.phone,
                location: self.location,
                resume_url: self.resume_url,
                comprehensive_resume_url: self.comprehensive_resume_url,
                background_image_url: self.background_image_url,
            },
        }
    }
}

#[async_trait]
impl ProfileRepository for PgProfileRepository {
    async fn find(&self) -> DomainResult<Option<Entity<Profile>>> {
        let row = sqlx::query_as!(
            ProfileRow,
            r#"
            SELECT id, full_name, headline, tagline, bio, avatar_url, email, phone, location,
                   resume_url, comprehensive_resume_url, background_image_url,
                   created_at, updated_at
            FROM profile
            WHERE id = 1
            "#
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(row.map(ProfileRow::into_entity))
    }

    async fn save(&self, p: &Profile) -> DomainResult<Entity<Profile>> {
        let row = sqlx::query_as!(
            ProfileRow,
            r#"
            INSERT INTO profile (id, full_name, headline, tagline, bio, avatar_url, email, phone,
                                 location, resume_url, comprehensive_resume_url, background_image_url)
            VALUES (1, $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            ON CONFLICT (id) DO UPDATE
                SET full_name = EXCLUDED.full_name,
                    headline = EXCLUDED.headline,
                    tagline = EXCLUDED.tagline,
                    bio = EXCLUDED.bio,
                    avatar_url = EXCLUDED.avatar_url,
                    email = EXCLUDED.email,
                    phone = EXCLUDED.phone,
                    location = EXCLUDED.location,
                    resume_url = EXCLUDED.resume_url,
                    comprehensive_resume_url = EXCLUDED.comprehensive_resume_url,
                    background_image_url = EXCLUDED.background_image_url
            RETURNING id, full_name, headline, tagline, bio, avatar_url, email, phone, location,
                      resume_url, comprehensive_resume_url, background_image_url,
                      created_at, updated_at
            "#,
            p.full_name,
            p.headline,
            p.tagline,
            p.bio,
            p.avatar_url,
            p.email,
            p.phone,
            p.location,
            p.resume_url,
            p.comprehensive_resume_url,
            p.background_image_url,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(row.into_entity())
    }
}
