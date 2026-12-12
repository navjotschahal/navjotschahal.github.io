use async_trait::async_trait;
use chrono::{DateTime, Utc};
use portfolio_domain::DomainResult;
use portfolio_domain::model::{Entity, Id, Research, Visibility};
use portfolio_domain::repository::CrudRepository;
use sqlx::PgPool;
use sqlx::types::Json;

use super::media::{MediaOwner, MediaRow, replace_media, to_domain};
use crate::error::db_error;

#[derive(Debug, Clone)]
pub struct PgResearchRepository {
    pool: PgPool,
}

impl PgResearchRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// The single read query: all rows (`id = None`) or one row, with media.
    async fn select(&self, id: Option<Id>, visibility: Visibility) -> DomainResult<Vec<Entity<Research>>> {
        sqlx::query_as!(
            ResearchRow,
            r#"
            SELECT r.id, r.title, r.description, r.abstract AS abstract_text, r.tags, r.year,
                   r.venue, r.paper_url, r.code_url, r.authors, r.badge, r.sort_order,
                   r.is_published, r.created_at, r.updated_at,
                   COALESCE((
                       SELECT json_agg(json_build_object(
                                  'kind', m.kind, 'url', m.url,
                                  'posterUrl', m.poster_url, 'altText', m.alt_text)
                              ORDER BY rm.position)
                       FROM research_media rm
                       JOIN media_assets m ON m.id = rm.media_id
                       WHERE rm.research_id = r.id
                   ), '[]'::json) AS "media!: Json<Vec<MediaRow>>"
            FROM research r
            WHERE ($1::BOOLEAN OR r.is_published)
              AND ($2::BIGINT IS NULL OR r.id = $2)
            ORDER BY r.sort_order, r.id
            "#,
            visibility.includes_unpublished(),
            id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?
        .into_iter()
        .map(ResearchRow::into_entity)
        .collect()
    }
}

struct ResearchRow {
    id: i64,
    title: String,
    description: String,
    abstract_text: String,
    tags: Vec<String>,
    year: i32,
    venue: Option<String>,
    paper_url: Option<String>,
    code_url: Option<String>,
    authors: Vec<String>,
    badge: Option<String>,
    sort_order: i32,
    is_published: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    media: Json<Vec<MediaRow>>,
}

impl ResearchRow {
    fn into_entity(self) -> DomainResult<Entity<Research>> {
        Ok(Entity {
            id: self.id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            data: Research {
                title: self.title,
                description: self.description,
                abstract_text: self.abstract_text,
                tags: self.tags,
                year: self.year,
                venue: self.venue,
                paper_url: self.paper_url,
                code_url: self.code_url,
                authors: self.authors,
                badge: self.badge,
                sort_order: self.sort_order,
                is_published: self.is_published,
                media: to_domain(self.media.0)?,
            },
        })
    }
}

#[async_trait]
impl CrudRepository<Research> for PgResearchRepository {
    async fn find_all(&self, visibility: Visibility) -> DomainResult<Vec<Entity<Research>>> {
        self.select(None, visibility).await
    }

    async fn find_by_id(&self, id: Id, visibility: Visibility) -> DomainResult<Option<Entity<Research>>> {
        Ok(self.select(Some(id), visibility).await?.into_iter().next())
    }

    async fn create(&self, r: &Research) -> DomainResult<Entity<Research>> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let id = sqlx::query_scalar!(
            r#"
            INSERT INTO research (title, description, abstract, tags, year, venue, paper_url,
                                  code_url, authors, badge, sort_order, is_published)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            RETURNING id
            "#,
            r.title,
            r.description,
            r.abstract_text,
            &r.tags,
            r.year,
            r.venue,
            r.paper_url,
            r.code_url,
            &r.authors,
            r.badge,
            r.sort_order,
            r.is_published,
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(db_error)?;
        replace_media(&mut tx, MediaOwner::Research, id, &r.media)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        self.reload(id).await
    }

    async fn update(&self, id: Id, r: &Research) -> DomainResult<Option<Entity<Research>>> {
        let mut tx = self.pool.begin().await.map_err(db_error)?;
        let updated = sqlx::query_scalar!(
            r#"
            UPDATE research
               SET title = $1, description = $2, abstract = $3, tags = $4, year = $5,
                   venue = $6, paper_url = $7, code_url = $8, authors = $9, badge = $10,
                   sort_order = $11, is_published = $12
             WHERE id = $13
            RETURNING id
            "#,
            r.title,
            r.description,
            r.abstract_text,
            &r.tags,
            r.year,
            r.venue,
            r.paper_url,
            r.code_url,
            &r.authors,
            r.badge,
            r.sort_order,
            r.is_published,
            id,
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(db_error)?;
        if updated.is_none() {
            return Ok(None);
        }
        replace_media(&mut tx, MediaOwner::Research, id, &r.media)
            .await
            .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;

        self.reload(id).await.map(Some)
    }

    async fn delete(&self, id: Id) -> DomainResult<bool> {
        let result = sqlx::query!("DELETE FROM research WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(result.rows_affected() > 0)
    }
}

impl PgResearchRepository {
    async fn reload(&self, id: Id) -> DomainResult<Entity<Research>> {
        self.find_by_id(id, Visibility::All)
            .await?
            .ok_or_else(|| portfolio_domain::DomainError::not_found("research", id))
    }
}
