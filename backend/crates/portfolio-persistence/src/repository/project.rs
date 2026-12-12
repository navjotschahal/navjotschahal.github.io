use async_trait::async_trait;
use chrono::{DateTime, Utc};
use portfolio_domain::model::{Entity, Id, Project, ProjectStatus, Visibility};
use portfolio_domain::repository::CrudRepository;
use portfolio_domain::{DomainError, DomainResult};
use sqlx::PgPool;
use sqlx::types::Json;

use super::media::{MediaOwner, MediaRow, replace_media, to_domain};
use crate::error::{corrupt, db_error};

#[derive(Debug, Clone)]
pub struct PgProjectRepository {
    pool: PgPool,
}

impl PgProjectRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn select(&self, id: Option<Id>, visibility: Visibility) -> DomainResult<Vec<Entity<Project>>> {
        sqlx::query_as!(
            ProjectRow,
            r#"
            SELECT p.id, p.title, p.description, p.tags, p.status, p.year, p.github_url,
                   p.live_url, p.report_url, p.highlights, p.badge, p.sort_order,
                   p.is_published, p.created_at, p.updated_at,
                   COALESCE((
                       SELECT json_agg(json_build_object(
                                  'kind', m.kind, 'url', m.url,
                                  'posterUrl', m.poster_url, 'altText', m.alt_text)
                              ORDER BY pm.position)
                       FROM project_media pm
                       JOIN media_assets m ON m.id = pm.media_id
                       WHERE pm.project_id = p.id
                   ), '[]'::json) AS "media!: Json<Vec<MediaRow>>"
            FROM projects p
            WHERE ($1::BOOLEAN OR p.is_published)
              AND ($2::BIGINT IS NULL OR p.id = $2)
            ORDER BY p.sort_order, p.id
            "#,
            visibility.includes_unpublished(),
            id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?
        .into_iter()
        .map(ProjectRow::into_entity)
        .collect()
    }

    async fn reload(&self, id: Id) -> DomainResult<Entity<Project>> {
        self.find_by_id(id, Visibility::All)
            .await?
            .ok_or_else(|| DomainError::not_found("project", id))
    }
}

struct ProjectRow {
    id: i64,
    title: String,
    description: String,
    tags: Vec<String>,
    status: String,
    year: i32,
    github_url: Option<String>,
    live_url: Option<String>,
    report_url: Option<String>,
    highlights: Vec<String>,
    badge: Option<String>,
    sort_order: i32,
    is_published: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    media: Json<Vec<MediaRow>>,
}

impl ProjectRow {
    fn into_entity(self) -> DomainResult<Entity<Project>> {
        Ok(Entity {
            id: self.id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            data: Project {
                title: self.title,
                description: self.description,
                tags: self.tags,
                status: self.status.parse::<ProjectStatus>().map_err(corrupt)?,
                year: self.year,
                github_url: self.github_url,
                live_url: self.live_url,
                report_url: self.report_url,
                highlights: self.highlights,
                badge: self.badge,
                sort_order: self.sort_order,
                is_published: self.is_published,
                media: to_domain(self.media.0)?,
            },
        })
    }
}

#[async_trait]
impl CrudRepository<Project> for PgProjectRepository {
    async fn find_all(&self, visibility: Visibility) -> DomainResult<Vec<Entity<Project>>> {
        self.select(None, visibility).await
    }

    async fn find_by_id(&self, id: Id, visibility: Visibility) -> DomainResult<Option<Entity<Project>>> {
        Ok(self.select(Some(id), visibility).await?.into_iter().next())
    }

    async fn create(&self, p: &Project) -> DomainResult<Entity<Project>> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let id = sqlx::query_scalar!(
            r#"
            INSERT INTO projects (title, description, tags, status, year, github_url, live_url,
                                  report_url, highlights, badge, sort_order, is_published)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING id
            "#,
            p.title,
            p.description,
            &p.tags,
            p.status.as_str(),
            p.year,
            p.github_url,
            p.live_url,
            p.report_url,
            &p.highlights,
            p.badge,
            p.sort_order,
            p.is_published,
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(db_error)?;
        replace_media(&mut tx, MediaOwner::Project, id, &p.media)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        self.reload(id).await
    }

    async fn update(&self, id: Id, p: &Project) -> DomainResult<Option<Entity<Project>>> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let updated = sqlx::query_scalar!(
            r#"
            UPDATE projects
               SET title = $1, description = $2, tags = $3, status = $4, year = $5,
                   github_url = $6, live_url = $7, report_url = $8, highlights = $9,
                   badge = $10, sort_order = $11, is_published = $12
             WHERE id = $13
            RETURNING id
            "#,
            p.title,
            p.description,
            &p.tags,
            p.status.as_str(),
            p.year,
            p.github_url,
            p.live_url,
            p.report_url,
            &p.highlights,
            p.badge,
            p.sort_order,
            p.is_published,
            id,
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        if updated.is_none() {
            return Ok(None);
        }
        replace_media(&mut tx, MediaOwner::Project, id, &p.media)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        self.reload(id).await.map(Some)
    }

    async fn delete(&self, id: Id) -> DomainResult<bool> {
        let result = sqlx::query!("DELETE FROM projects WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(result.rows_affected() > 0)
    }
}
