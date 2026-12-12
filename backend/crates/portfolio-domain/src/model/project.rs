use super::media::validate_media;
use super::{Content, MediaItem, string_enum};
use crate::DomainResult;
use crate::validation::{MAX_LONG_TEXT, MAX_TITLE, Validator};

string_enum!(
    ProjectStatus, "project status" {
        Planned => "planned",
        InProgress => "in_progress",
        Completed => "completed",
        Archived => "archived",
    }
);

/// An engineering or course project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub status: ProjectStatus,
    pub year: i32,
    pub github_url: Option<String>,
    pub live_url: Option<String>,
    pub report_url: Option<String>,
    pub highlights: Vec<String>,
    pub badge: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub media: Vec<MediaItem>,
}

impl Content for Project {
    const NAME: &'static str = "project";

    fn validate(&self) -> DomainResult<()> {
        let mut v = Validator::new();
        v.required("title", &self.title, MAX_TITLE)
            .required("description", &self.description, MAX_LONG_TEXT)
            .list("tags", &self.tags)
            .year("year", self.year)
            .optional_link("githubUrl", self.github_url.as_deref())
            .optional_link("liveUrl", self.live_url.as_deref())
            .optional_link("reportUrl", self.report_url.as_deref())
            .list("highlights", &self.highlights)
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
