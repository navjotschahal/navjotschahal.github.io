use super::Content;
use crate::DomainResult;
use crate::validation::Validator;

/// A link to the owner's profile elsewhere: GitHub, LinkedIn, Google Scholar,
/// ORCID, Semantic Scholar, ...
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileLink {
    pub platform: String,
    pub url: String,
    /// Icon key the frontend understands, e.g. "github", "orcid".
    pub icon: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
}

impl Content for ProfileLink {
    const NAME: &'static str = "profile link";

    fn validate(&self) -> DomainResult<()> {
        let mut v = Validator::new();
        v.required("platform", &self.platform, 100)
            .optional("icon", self.icon.as_deref(), 50);
        if self.url.starts_with("mailto:") {
            v.link("url", &self.url);
        } else {
            v.absolute_url("url", &self.url);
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
