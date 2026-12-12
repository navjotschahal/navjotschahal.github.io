use async_trait::async_trait;
use chrono::{DateTime, Utc};
use portfolio_domain::model::{Entity, Id, ProfileLink, Visibility};
use portfolio_domain::repository::CrudRepository;
use portfolio_domain::{DomainError, DomainResult};
use sqlx::PgPool;

use crate::error::db_error;

#[derive(Debug, Clone)]
pub struct PgLinkRepository {
    pool: PgPool,
}

impl PgLinkRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn select(&self, id: Option<Id>, visibility: Visibility) -> DomainResult<Vec<Entity<ProfileLink>>> {
        let rows = sqlx::query_as!(
            LinkRow,
            r#"
            SELECT id, platform, url, icon, sort_order, is_published, created_at, updated_at
            FROM profile_links
            WHERE ($1::BOOLEAN OR is_published)
              AND ($2::BIGINT IS NULL OR id = $2)
            ORDER BY sort_order, id
            "#,
            visibility.includes_unpublished(),
            id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?;
        Ok(rows.into_iter().map(LinkRow::into_entity).collect())
    }

    async fn reload(&self, id: Id) -> DomainResult<Entity<ProfileLink>> {
        self.find_by_id(id, Visibility::All)
            .await?
            .ok_or_else(|| DomainError::not_found("profile link", id))
    }
}

struct LinkRow {
    id: i64,
    platform: String,
    url: String,
    icon: Option<String>,
    sort_order: i32,
    is_published: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl LinkRow {
    fn into_entity(self) -> Entity<ProfileLink> {
        Entity {
            id: self.id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            data: ProfileLink {
                platform: self.platform,
                url: self.url,
                icon: self.icon,
                sort_order: self.sort_order,
                is_published: self.is_published,
            },
        }
    }
}

#[async_trait]
impl CrudRepository<ProfileLink> for PgLinkRepository {
    async fn find_all(&self, visibility: Visibility) -> DomainResult<Vec<Entity<ProfileLink>>> {
        self.select(None, visibility).await
    }

    async fn find_by_id(&self, id: Id, visibility: Visibility) -> DomainResult<Option<Entity<ProfileLink>>> {
        Ok(self.select(Some(id), visibility).await?.into_iter().next())
    }

    async fn create(&self, l: &ProfileLink) -> DomainResult<Entity<ProfileLink>> {
        let id = sqlx::query_scalar!(
            r#"
            INSERT INTO profile_links (platform, url, icon, sort_order, is_published)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
            l.platform,
            l.url,
            l.icon,
            l.sort_order,
            l.is_published,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(db_error)?;

        self.reload(id).await
    }

    async fn update(&self, id: Id, l: &ProfileLink) -> DomainResult<Option<Entity<ProfileLink>>> {
        let updated = sqlx::query_scalar!(
            r#"
            UPDATE profile_links
               SET platform = $1, url = $2, icon = $3, sort_order = $4, is_published = $5
             WHERE id = $6
            RETURNING id
            "#,
            l.platform,
            l.url,
            l.icon,
            l.sort_order,
            l.is_published,
            id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(db_error)?;

        match updated {
            Some(_) => self.reload(id).await.map(Some),
            None => Ok(None),
        }
    }

    async fn delete(&self, id: Id) -> DomainResult<bool> {
        let result = sqlx::query!("DELETE FROM profile_links WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(result.rows_affected() > 0)
    }
}
