use super::{Content, string_enum};
use crate::DomainResult;
use crate::validation::{MAX_LONG_TEXT, MAX_TITLE, Validator};

string_enum!(
    DocumentKind, "document kind" {
        ResearchStatement => "research_statement",
        TeachingStatement => "teaching_statement",
        DiversityStatement => "diversity_statement",
        Cv => "cv",
        Resume => "resume",
        CoverLetter => "cover_letter",
        Other => "other",
    }
);

/// A standalone document such as a research statement or a CV.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub kind: DocumentKind,
    pub title: String,
    pub description: Option<String>,
    pub url: String,
    pub version_label: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
}

impl Content for Document {
    const NAME: &'static str = "document";

    fn validate(&self) -> DomainResult<()> {
        Validator::new()
            .required("title", &self.title, MAX_TITLE)
            .optional("description", self.description.as_deref(), MAX_LONG_TEXT)
            .link("url", &self.url)
            .optional("versionLabel", self.version_label.as_deref(), 100)
            .finish()
    }

    fn is_published(&self) -> bool {
        self.is_published
    }

    fn sort_order(&self) -> i32 {
        self.sort_order
    }
}
