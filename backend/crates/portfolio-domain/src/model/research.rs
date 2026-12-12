use super::media::validate_media;
use super::{Content, MediaItem};
use crate::DomainResult;
use crate::validation::{MAX_LONG_TEXT, MAX_SHORT_TEXT, MAX_TITLE, Validator};

/// A research project or line of work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Research {
    pub title: String,
    pub description: String,
    pub abstract_text: String,
    pub tags: Vec<String>,
    pub year: i32,
    pub venue: Option<String>,
    pub paper_url: Option<String>,
    pub code_url: Option<String>,
    pub authors: Vec<String>,
    pub badge: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub media: Vec<MediaItem>,
}

impl Content for Research {
    const NAME: &'static str = "research";

    fn validate(&self) -> DomainResult<()> {
        let mut v = Validator::new();
        v.required("title", &self.title, MAX_TITLE)
            .required("description", &self.description, MAX_LONG_TEXT)
            .required("abstract", &self.abstract_text, MAX_LONG_TEXT)
            .list("tags", &self.tags)
            .year("year", self.year)
            .optional("venue", self.venue.as_deref(), MAX_SHORT_TEXT)
            .optional_link("paperUrl", self.paper_url.as_deref())
            .optional_link("codeUrl", self.code_url.as_deref())
            .list("authors", &self.authors)
            .optional("badge", self.badge.as_deref(), 100);
        validate_media(&mut v, &self.media);
        v.finish()
    }

    fn is_published(&self) -> bool {
        self.is_published
    }

    fn sort_order(&self) -> i32 {
        self.sort_order
    }
}
