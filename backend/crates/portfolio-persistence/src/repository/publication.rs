use async_trait::async_trait;
use chrono::{DateTime, Utc};
use portfolio_domain::model::{
    Entity, Id, Publication, PublicationStatus, PublicationType, Visibility,
};
use portfolio_domain::repository::CrudRepository;
use portfolio_domain::{DomainError, DomainResult};
use sqlx::PgPool;

use crate::error::{corrupt, db_error};

#[derive(Debug, Clone)]
pub struct PgPublicationRepository {
    pool: PgPool,
}

impl PgPublicationRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn select(&self, id: Option<Id>, visibility: Visibility) -> DomainResult<Vec<Entity<Publication>>> {
        sqlx::query_as!(
            PublicationRow,
            r#"
            SELECT id, title, authors, venue, year, publication_type, status,
                   abstract AS abstract_text, doi, arxiv_id, url, pdf_url, scholar_url,
                   orcid_put_code, bibtex, research_id, sort_order, is_published,
                   created_at, updated_at
            FROM publications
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
        .map(PublicationRow::into_entity)
        .collect()
    }

    async fn reload(&self, id: Id) -> DomainResult<Entity<Publication>> {
        self.find_by_id(id, Visibility::All)
            .await?
            .ok_or_else(|| DomainError::not_found("publication", id))
    }
}

struct PublicationRow {
    id: i64,
    title: String,
    authors: Vec<String>,
    venue: Option<String>,
    year: i32,
    publication_type: String,
    status: String,
    abstract_text: Option<String>,
    doi: Option<String>,
    arxiv_id: Option<String>,
    url: Option<String>,
    pdf_url: Option<String>,
    scholar_url: Option<String>,
    orcid_put_code: Option<i64>,
    bibtex: Option<String>,
    research_id: Option<i64>,
    sort_order: i32,
    is_published: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl PublicationRow {
    fn into_entity(self) -> DomainResult<Entity<Publication>> {
        Ok(Entity {
            id: self.id,
            created_at: self.created_at,
            updated_at: self.updated_at,
            data: Publication {
                title: self.title,
                authors: self.authors,
                venue: self.venue,
                year: self.year,
                publication_type: self
                    .publication_type
                    .parse::<PublicationType>()
                    .map_err(corrupt)?,
                status: self.status.parse::<PublicationStatus>().map_err(corrupt)?,
                abstract_text: self.abstract_text,
                doi: self.doi,
                arxiv_id: self.arxiv_id,
                url: self.url,
                pdf_url: self.pdf_url,
                scholar_url: self.scholar_url,
                orcid_put_code: self.orcid_put_code,
                bibtex: self.bibtex,
                research_id: self.research_id,
                sort_order: self.sort_order,
                is_published: self.is_published,
            },
        })
    }
}

#[async_trait]
impl CrudRepository<Publication> for PgPublicationRepository {
    async fn find_all(&self, visibility: Visibility) -> DomainResult<Vec<Entity<Publication>>> {
        self.select(None, visibility).await
    }

    async fn find_by_id(&self, id: Id, visibility: Visibility) -> DomainResult<Option<Entity<Publication>>> {
        Ok(self.select(Some(id), visibility).await?.into_iter().next())
    }

    async fn create(&self, p: &Publication) -> DomainResult<Entity<Publication>> {
        let id = sqlx::query_scalar!(
            r#"
            INSERT INTO publications (title, authors, venue, year, publication_type, status,
                                      abstract, doi, arxiv_id, url, pdf_url, scholar_url,
                                      orcid_put_code, bibtex, research_id, sort_order, is_published)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
            RETURNING id
            "#,
            p.title,
            &p.authors,
            p.venue,
            p.year,
            p.publication_type.as_str(),
            p.status.as_str(),
            p.abstract_text,
            p.doi,
            p.arxiv_id,
            p.url,
            p.pdf_url,
            p.scholar_url,
            p.orcid_put_code,
            p.bibtex,
            p.research_id,
            p.sort_order,
            p.is_published,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(db_error)?;

        self.reload(id).await
    }

    async fn update(&self, id: Id, p: &Publication) -> DomainResult<Option<Entity<Publication>>> {
        let updated = sqlx::query_scalar!(
            r#"
            UPDATE publications
               SET title = $1, authors = $2, venue = $3, year = $4, publication_type = $5,
                   status = $6, abstract = $7, doi = $8, arxiv_id = $9, url = $10,
                   pdf_url = $11, scholar_url = $12, orcid_put_code = $13, bibtex = $14,
                   research_id = $15, sort_order = $16, is_published = $17
             WHERE id = $18
            RETURNING id
            "#,
            p.title,
            &p.authors,
            p.venue,
            p.year,
            p.publication_type.as_str(),
            p.status.as_str(),
            p.abstract_text,
            p.doi,
            p.arxiv_id,
            p.url,
            p.pdf_url,
            p.scholar_url,
            p.orcid_put_code,
            p.bibtex,
            p.research_id,
            p.sort_order,
            p.is_published,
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
        let result = sqlx::query!("DELETE FROM publications WHERE id = $1", id)
            .execute(&self.pool)
            .await
            .map_err(db_error)?;
        Ok(result.rows_affected() > 0)
    }
}
