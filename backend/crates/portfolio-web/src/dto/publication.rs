use chrono::{DateTime, Utc};
use portfolio_domain::DomainError;
use portfolio_domain::model::{Entity, Publication};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{api_enum, clean, default_true};

api_enum!(PublicationType {
    Journal,
    Conference,
    Workshop,
    Preprint,
    Thesis,
    Poster,
    BookChapter,
    Other,
});

api_enum!(PublicationStatus { Published, Accepted, UnderReview, InPreparation });

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicationRequest {
    pub title: String,
    #[serde(default)]
    pub authors: Vec<String>,
    pub venue: Option<String>,
    pub year: i32,
    pub publication_type: PublicationType,
    pub status: PublicationStatus,
    #[serde(rename = "abstract")]
    pub abstract_text: Option<String>,
    /// Bare DOI, e.g. `10.1109/ICRA.2026.12345`.
    pub doi: Option<String>,
    pub arxiv_id: Option<String>,
    pub url: Option<String>,
    pub pdf_url: Option<String>,
    pub scholar_url: Option<String>,
    pub orcid_put_code: Option<i64>,
    pub bibtex: Option<String>,
    pub research_id: Option<i64>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub is_published: bool,
}

impl TryFrom<PublicationRequest> for Publication {
    type Error = DomainError;

    fn try_from(p: PublicationRequest) -> Result<Self, Self::Error> {
        Ok(Self {
            title: p.title.trim().to_owned(),
            authors: p.authors,
            venue: clean(p.venue),
            year: p.year,
            publication_type: p.publication_type.into(),
            status: p.status.into(),
            abstract_text: clean(p.abstract_text),
            doi: clean(p.doi),
            arxiv_id: clean(p.arxiv_id),
            url: clean(p.url),
            pdf_url: clean(p.pdf_url),
            scholar_url: clean(p.scholar_url),
            orcid_put_code: p.orcid_put_code,
            bibtex: clean(p.bibtex),
            research_id: p.research_id,
            sort_order: p.sort_order,
            is_published: p.is_published,
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicationResponse {
    pub id: i64,
    pub title: String,
    pub authors: Vec<String>,
    pub venue: Option<String>,
    pub year: i32,
    pub publication_type: PublicationType,
    pub status: PublicationStatus,
    #[serde(rename = "abstract")]
    pub abstract_text: Option<String>,
    pub doi: Option<String>,
    pub arxiv_id: Option<String>,
    pub url: Option<String>,
    pub pdf_url: Option<String>,
    pub scholar_url: Option<String>,
    pub orcid_put_code: Option<i64>,
    pub bibtex: Option<String>,
    pub research_id: Option<i64>,
    pub sort_order: i32,
    pub is_published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Entity<Publication>> for PublicationResponse {
    fn from(e: Entity<Publication>) -> Self {
        let p = e.data;
        Self {
            id: e.id,
            title: p.title,
            authors: p.authors,
            venue: p.venue,
            year: p.year,
            publication_type: p.publication_type.into(),
            status: p.status.into(),
            abstract_text: p.abstract_text,
            doi: p.doi,
            arxiv_id: p.arxiv_id,
            url: p.url,
            pdf_url: p.pdf_url,
            scholar_url: p.scholar_url,
            orcid_put_code: p.orcid_put_code,
            bibtex: p.bibtex,
            research_id: p.research_id,
            sort_order: p.sort_order,
            is_published: p.is_published,
            created_at: e.created_at,
            updated_at: e.updated_at,
        }
    }
}
