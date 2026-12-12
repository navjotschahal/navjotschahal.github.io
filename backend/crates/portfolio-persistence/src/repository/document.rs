use async_trait::async_trait;
use chrono::{DateTime, Utc};
use portfolio_domain::model::{Document, DocumentKind, Entity, Id, Visibility};
use portfolio_domain::repository::CrudRepository;
use portfolio_domain::{DomainError, DomainResult};
use sqlx::PgPool;

use crate::error::{corrupt, db_error};

#[derive(Debug, Clone)]
pub struct PgDocumentRepository {
    pool: PgPool,
}

impl PgDocumentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn select(&self, id: Option<Id>, visibility: Visibility) -> DomainResult<Vec<Entity<Document>>> {
        sqlx::query_as!(
            DocumentRow,
            r#"
            SELECT id, kind, title, description, url, version_label, sort_order, is_published,
                   created_at, updated_at
            FROM documents
            WHERE ($1::BOOLEAN OR is_published)
              AND ($2::BIGINT IS NULL OR id = $2)
            ORDER BY sort_order, id
            "#,
            visibility.includes_unpublished(),
            id,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error)?
        .into_iter()
        .map(DocumentRow::into_entity)
        .collect()
    }

    async fn reload(&self, id: Id) -> DomainResult<Entity<Document>> {
        self.find_by_id(id, Visibility::All)
            .await?
            .ok_or_else(|| DomainError::not_found("document", id))
    }
}

struct DocumentRow {
    id: i64,
    kind: String,
    title: String,
    description: Option<String>,
    url: String,
    version_label: Option<String>,
    sort_order: i32,
    is_published: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl DocumentRow {
    fn into_entity(self) -> DomainResult<Entity<Document>> {
        Ok(Entity {
            id: self.id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            data: Document {
                kind: self.kind.parse::<DocumentKind>().map_err(corrupt)?,
                title: self.title,
                description: self.description,
                url: self.url,
                version_label: self.version_label,
                sort_order: self.sort_order,
                is_published: self.is_published,
            },
        })
    }
}

#[async_trait]
impl CrudRepository<Document> for PgDocumentRepository {
    async fn find_all(&self, visibility: Visibility) -> DomainResult<Vec<Entity<Document>>> {
        self.select(None, visibility).await
    }

    async fn find_by_id(&self, id: Id, visibility: Visibility) -> DomainResult<Option<Entity<Document>>> {
        Ok(self.select(Some(id), visibility).await?.into_iter().next())
    }

    async fn create(&self, d: &Document) -> DomainResult<Entity<Document>> {
        let id = sqlx::query_scalar!(
            r#"
            INSERT INTO documents (kind, title, description, url, version_label, sort_order, is_published)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
            d.kind.as_str(),
            d.title,
            d.description,
            d.url,
            d.version_label,
            d.sort_order,
            d.is_published,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(db_error)?;

        self.reload(id).await
    }

    async fn update(&self, id: Id, d: &Document) -> DomainResult<Option<Entity<Document>>> {
        let updated = sqlx::query_scalar!(
            r#"
            UPDATE documents
               SET kind = $1, title = $2, description = $3, url = $4, version_label = $5,
                   sort_order = $6, is_published = $7
             WHERE id = $8
            RETURNING id
            "#,
            d.kind.as_str(),
            d.title,
            d.description,
            d.url,
            d.version_label,
            d.sort_order,
            d.is_published,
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
        let result = sqlx::query!("DELETE FROM documents WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(result.rows_affected() > 0)
    }
}
