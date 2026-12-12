use super::{Content, Id, string_enum};
use crate::DomainResult;
use crate::validation::{MAX_LONG_TEXT, MAX_SHORT_TEXT, Validator};

string_enum!(
    PublicationType, "publication type" {
        Journal => "journal",
        Conference => "conference",
        Workshop => "workshop",
        Preprint => "preprint",
        Thesis => "thesis",
        Poster => "poster",
        BookChapter => "book_chapter",
        Other => "other",
    }
);

string_enum!(
    PublicationStatus, "publication status" {
        Published => "published",
        Accepted => "accepted",
        UnderReview => "under_review",
        InPreparation => "in_preparation",
    }
);

/// A paper, preprint, thesis or poster. Identifiers allow future imports from
/// ORCID and Crossref to update existing rows instead of duplicating them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publication {
    pub title: String,
    pub authors: Vec<String>,
    pub venue: Option<String>,
    pub year: i32,
    pub publication_type: PublicationType,
    pub status: PublicationStatus,
    pub abstract_text: Option<String>,
    pub doi: Option<String>,
    pub arxiv_id: Option<String>,
    pub url: Option<String>,
    pub pdf_url: Option<String>,
    pub scholar_url: Option<String>,
    pub orcid_put_code: Option<i64>,
    pub bibtex: Option<String>,
    /// Research entry this paper came out of, if any.
    pub research_id: Option<Id>,
    pub sort_order: i32,
    pub is_published: bool,
}

impl Content for Publication {
    const NAME: &'static str = "publication";

    fn validate(&self) -> DomainResult<()> {
        let mut v = Validator::new();
        v.required("title", &self.title, 500)
            .list("authors", &self.authors)
            .optional("venue", self.venue.as_deref(), MAX_SHORT_TEXT)
            .year("year", self.year)
            .optional("abstract", self.abstract_text.as_deref(), MAX_LONG_TEXT)
            .optional("doi", self.doi.as_deref(), 255)
            .optional("arxivId", self.arxiv_id.as_deref(), 50)
            .optional_link("url", self.url.as_deref())
            .optional_link("pdfUrl", self.pdf_url.as_deref())
            .optional("bibtex", self.bibtex.as_deref(), MAX_LONG_TEXT);
        if let Some(doi) = &self.doi {
            v.check(doi.starts_with("10."), "doi", "must start with '10.' (bare DOI, no URL)");
        }
        if let Some(url) = &self.scholar_url {
            v.absolute_url("scholarUrl", url);
        }
        if let Some(code) = self.orcid_put_code {
            v.check(code > 0, "orcidPutCode", "must be positive");
        }
        v.finish()
    }

    fn is_published(&self) -> bool {
        self.is_published
    }

    fn sort_order(&self) -> i32 {
        self.sort_order
    }
}
