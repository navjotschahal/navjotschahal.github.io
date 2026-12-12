use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use portfolio_domain::model::{Entity, Experience, Id, Visibility};
use portfolio_domain::repository::CrudRepository;
use portfolio_domain::{DomainError, DomainResult};
use sqlx::PgPool;
use sqlx::types::Json;

use super::media::{MediaOwner, MediaRow, replace_media, to_domain};
use crate::error::db_error;

#[derive(Debug, Clone)]
pub struct PgExperienceRepository {
    pool: PgPool,
}

impl PgExperienceRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn select(&self, id: Option<Id>, visibility: Visibility) -> DomainResult<Vec<Entity<Experience>>> {
        sqlx::query_as!(
            ExperienceRow,
            r#"
            SELECT e.id, e.role, e.organization, e.location, e.employment_type, e.start_date,
                   e.end_date, e.description, e.highlights, e.technologies, e.badge,
                   e.sort_order, e.is_published, e.created_at, e.updated_at,
                   COALESCE((
                       SELECT json_agg(json_build_object(
                                  'kind', m.kind, 'url', m.url,
                                  'posterUrl', m.poster_url, 'altText', m.alt_text)
                              ORDER BY em.position)
                       FROM experience_media em
                       JOIN media_assets m ON m.id = em.media_id
                       WHERE em.experience_id = e.id
                   ), '[]'::json) AS "media!: Json<Vec<MediaRow>>"
            FROM experience e
            WHERE ($1::BOOLEAN OR e.is_published)
              AND ($2::BIGINT IS NULL OR e.id = $2)
            ORDER BY e.sort_order, e.id
            "#,
            visibility.includes_unpublished(),
            id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?
        .into_iter()
        .map(ExperienceRow::into_entity)
        .collect()
    }

    async fn reload(&self, id: Id) -> DomainResult<Entity<Experience>> {
        self.find_by_id(id, Visibility::All)
            .await?
            .ok_or_else(|| DomainError::not_found("experience", id))
    }
}

struct ExperienceRow {
    id: i64,
    role: String,
    organization: String,
    location: Option<String>,
    employment_type: String,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
    description: String,
    highlights: Vec<String>,
    technologies: Vec<String>,
    badge: Option<String>,
    sort_order: i32,
    is_published: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    media: Json<Vec<MediaRow>>,
}

impl ExperienceRow {
    fn into_entity(self) -> DomainResult<Entity<Experience>> {
        Ok(Entity {
            id: self.id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            data: Experience {
                role: self.role,
                organization: self.organization,
                location: self.location,
                employment_type: self.employment_type,
                start_date: self.start_date,
                end_date: self.end_date,
                description: self.description,
                highlights: self.highlights,
                technologies: self.technologies,
                badge: self.badge,
                sort_order: self.sort_order,
                is_published: self.is_published,
                media: to_domain(self.media.0)?,
            },
        })
    }
}

#[async_trait]
impl CrudRepository<Experience> for PgExperienceRepository {
    async fn find_all(&self, visibility: Visibility) -> DomainResult<Vec<Entity<Experience>>> {
        self.select(None, visibility).await
    }

    async fn find_by_id(&self, id: Id, visibility: Visibility) -> DomainResult<Option<Entity<Experience>>> {
        Ok(self.select(Some(id), visibility).await?.into_iter().next())
    }

    async fn create(&self, e: &Experience) -> DomainResult<Entity<Experience>> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let id = sqlx::query_scalar!(
            r#"
            INSERT INTO experience (role, organization, location, employment_type, start_date,
                                    end_date, description, highlights, technologies, badge,
                                    sort_order, is_published)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING id
            "#,
            e.role,
            e.organization,
            e.location,
            e.employment_type,
            e.start_date,
            e.end_date,
            e.description,
            &e.highlights,
            &e.technologies,
            e.badge,
            e.sort_order,
            e.is_published,
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(db_error)?;
        replace_media(&mut tx, MediaOwner::Experience, id, &e.media)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        self.reload(id).await
    }

    async fn update(&self, id: Id, e: &Experience) -> DomainResult<Option<Entity<Experience>>> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let updated = sqlx::query_scalar!(
            r#"
            UPDATE experience
               SET role = $1, organization = $2, location = $3, employment_type = $4,
                   start_date = $5, end_date = $6, description = $7, highlights = $8,
                   technologies = $9, badge = $10, sort_order = $11, is_published = $12
             WHERE id = $13
            RETURNING id
            "#,
            e.role,
            e.organization,
            e.location,
            e.employment_type,
            e.start_date,
            e.end_date,
            e.description,
            &e.highlights,
            &e.technologies,
            e.badge,
            e.sort_order,
            e.is_published,
            id,
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        if updated.is_none() {
            return Ok(None);
        }
        replace_media(&mut tx, MediaOwner::Experience, id, &e.media)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        self.reload(id).await.map(Some)
    }

    async fn delete(&self, id: Id) -> DomainResult<bool> {
        let result = sqlx::query!("DELETE FROM experience WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(result.rows_affected() > 0)
    }
}
