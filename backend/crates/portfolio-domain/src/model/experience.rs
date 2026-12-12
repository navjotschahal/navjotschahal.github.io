use chrono::{Datelike, NaiveDate};

use super::media::validate_media;
use super::{Content, MediaItem};
use crate::DomainResult;
use crate::validation::{MAX_LONG_TEXT, MAX_SHORT_TEXT, MAX_TITLE, Validator};

/// A role: job, lab position, teaching assistantship, ...
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Experience {
    pub role: String,
    pub organization: String,
    pub location: Option<String>,
    /// Free text such as "Full-time", "Academic", "Teaching".
    pub employment_type: String,
    /// First day of the starting month.
    pub start_date: NaiveDate,
    /// First day of the final month; `None` while the role is current.
    pub end_date: Option<NaiveDate>,
    pub description: String,
    pub highlights: Vec<String>,
    pub technologies: Vec<String>,
    pub badge: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub media: Vec<MediaItem>,
}

impl Content for Experience {
    const NAME: &'static str = "experience";

    fn validate(&self) -> DomainResult<()> {
        let mut v = Validator::new();
        v.required("role", &self.role, MAX_TITLE)
            .required("company", &self.organization, MAX_TITLE)
            .optional("location", self.location.as_deref(), MAX_TITLE)
            .required("type", &self.employment_type, 100)
            .required("description", &self.description, MAX_LONG_TEXT)
            .list("highlights", &self.highlights)
            .list("technologies", &self.technologies)
            .optional("badge", self.badge.as_deref(), MAX_SHORT_TEXT)
            .check(
                self.start_date.day() == 1,
                "startDate",
                "must be the first day of a month",
            );
        if let Some(end) = self.end_date {
            v.check(end.day() == 1, "endDate", "must be the first day of a month")
                .check(end >= self.start_date, "endDate", "must not be before startDate");
        }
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
