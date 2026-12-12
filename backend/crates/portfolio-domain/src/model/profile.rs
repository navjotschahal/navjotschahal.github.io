use crate::DomainResult;
use crate::validation::{MAX_LONG_TEXT, MAX_SHORT_TEXT, MAX_TITLE, Validator};

/// The site owner. There is exactly one profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub full_name: String,
    pub headline: String,
    pub tagline: String,
    pub bio: String,
    pub avatar_url: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub location: Option<String>,
    pub resume_url: Option<String>,
    pub comprehensive_resume_url: Option<String>,
    pub background_image_url: Option<String>,
}

impl Profile {
    pub fn validate(&self) -> DomainResult<()> {
        let mut v = Validator::new();
        v.required("fullName", &self.full_name, 200)
            .required("headline", &self.headline, MAX_SHORT_TEXT)
            .required("tagline", &self.tagline, MAX_SHORT_TEXT)
            .required("bio", &self.bio, MAX_LONG_TEXT)
            .optional_link("avatarUrl", self.avatar_url.as_deref())
            .optional("email", self.email.as_deref(), 320)
            .optional("phone", self.phone.as_deref(), 50)
            .optional("location", self.location.as_deref(), MAX_TITLE)
            .optional_link("resumeUrl", self.resume_url.as_deref())
            .optional_link(
                "comprehensiveResumeUrl",
                self.comprehensive_resume_url.as_deref(),
            )
            .optional_link("backgroundImageUrl", self.background_image_url.as_deref());
        if let Some(email) = &self.email {
            v.check(email.contains('@'), "email", "must be an email address");
        }
        v.finish()
    }
}
