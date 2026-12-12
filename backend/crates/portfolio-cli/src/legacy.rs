//! One-time import of the site's original JSON content (`src/data/*.json`).
//!
//! Every record goes through the normal services, so it is validated exactly
//! like an API request. Placeholder links (`"#"`, `"-"`) become empty values.

use std::fmt;
use std::path::Path;

use anyhow::{Context, bail};
use chrono::NaiveDate;
use portfolio_domain::DomainError;
use portfolio_domain::model::{
    Experience, MediaItem, MediaKind, Profile, ProfileLink, Project, ProjectStatus, Research,
    Visibility,
};
use portfolio_service::Services;
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Debug, Default)]
pub struct ImportReport {
    links: usize,
    research: usize,
    projects: usize,
    experience: usize,
}

impl fmt::Display for ImportReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "imported profile, {} links, {} research, {} projects, {} experience entries",
            self.links, self.research, self.projects, self.experience
        )
    }
}

pub async fn import(services: &Services, dir: &Path, replace: bool) -> anyhow::Result<ImportReport> {
    let about: LegacyAbout = read(dir, "about.json")?;
    let research: Vec<LegacyResearch> = read(dir, "research.json")?;
    let projects: Vec<LegacyProject> = read(dir, "projects.json")?;
    let experience: Vec<LegacyExperience> = read(dir, "experience.json")?;

    if replace {
        services.maintenance.delete_all_content().await?;
    } else if services.profile.find().await?.is_some()
        || !services.research.list(Visibility::All).await?.is_empty()
        || !services.projects.list(Visibility::All).await?.is_empty()
        || !services.experience.list(Visibility::All).await?.is_empty()
    {
        bail!("the database already has content; re-run with --replace to overwrite it");
    }

    let mut report = ImportReport::default();

    services
        .profile
        .save(about.profile())
        .await
        .map_err(|e| describe(e, "about.json"))?;

    for (order, link) in about.social.into_iter().enumerate() {
        services
            .links
            .create(link.into_domain(sort_order(order)))
            .await
            .map_err(|e| describe(e, "about.json social"))?;
        report.links += 1;
    }
    for (order, item) in research.into_iter().enumerate() {
        let title = item.title.clone();
        services
            .research
            .create(item.into_domain(sort_order(order))?)
            .await
            .map_err(|e| describe(e, &title))?;
        report.research += 1;
    }
    for (order, item) in projects.into_iter().enumerate() {
        let title = item.title.clone();
        services
            .projects
            .create(item.into_domain(sort_order(order))?)
            .await
            .map_err(|e| describe(e, &title))?;
        report.projects += 1;
    }
    for (order, item) in experience.into_iter().enumerate() {
        let title = format!("{} at {}", item.role, item.company);
        services
            .experience
            .create(item.into_domain(sort_order(order))?)
            .await
            .map_err(|e| describe(e, &title))?;
        report.experience += 1;
    }

    Ok(report)
}

fn read<T: DeserializeOwned>(dir: &Path, file: &str) -> anyhow::Result<T> {
    let path = dir.join(file);
    let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

fn describe(error: DomainError, record: &str) -> anyhow::Error {
    anyhow::anyhow!("{record}: {error}")
}

fn sort_order(index: usize) -> i32 {
    i32::try_from(index * 10).unwrap_or(i32::MAX)
}

/// `"#"`, `"-"` and blank strings were placeholders in the old JSON.
fn link(value: Option<String>) -> Option<String> {
    value.filter(|v| {
        let v = v.trim();
        !v.is_empty() && v != "#" && v != "-"
    })
}

/// Parses "Jan 2026" into 2026-01-01; "Present" means no end date.
fn month(value: &str, field: &str) -> anyhow::Result<Option<NaiveDate>> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("present") || value.is_empty() {
        return Ok(None);
    }
    NaiveDate::parse_from_str(&format!("1 {value}"), "%d %b %Y")
        .map(Some)
        .with_context(|| format!("{field}: expected a month like 'Jan 2026', got '{value}'"))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyMedia {
    #[serde(rename = "type")]
    kind: String,
    url: String,
    poster: Option<String>,
}

fn media(items: Vec<LegacyMedia>) -> anyhow::Result<Vec<MediaItem>> {
    items
        .into_iter()
        .map(|m| {
            Ok(MediaItem {
                kind: m.kind.parse::<MediaKind>()?,
                url: m.url,
                poster_url: link(m.poster),
                alt_text: None,
            })
        })
        .collect()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyAbout {
    name: String,
    title: String,
    tagline: String,
    bio: String,
    avatar: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    location: Option<String>,
    resume_url: Option<String>,
    comprehensive_resume_url: Option<String>,
    background_image: Option<String>,
    #[serde(default)]
    social: Vec<LegacySocial>,
}

impl LegacyAbout {
    fn profile(&self) -> Profile {
        Profile {
            full_name: self.name.clone(),
            headline: self.title.clone(),
            tagline: self.tagline.clone(),
            bio: self.bio.clone(),
            avatar_url: link(self.avatar.clone()),
            email: link(self.email.clone()),
            phone: link(self.phone.clone()),
            location: link(self.location.clone()),
            resume_url: link(self.resume_url.clone()),
            comprehensive_resume_url: link(self.comprehensive_resume_url.clone()),
            background_image_url: link(self.background_image.clone()),
        }
    }
}

#[derive(Debug, Deserialize)]
struct LegacySocial {
    platform: String,
    url: String,
    icon: Option<String>,
}

impl LegacySocial {
    fn into_domain(self, sort_order: i32) -> ProfileLink {
        ProfileLink {
            platform: self.platform,
            url: self.url,
            icon: self.icon,
            sort_order,
            is_published: true,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyResearch {
    title: String,
    description: String,
    #[serde(rename = "abstract")]
    abstract_text: String,
    #[serde(default)]
    tags: Vec<String>,
    year: i32,
    venue: Option<String>,
    paper_url: Option<String>,
    code_url: Option<String>,
    #[serde(default)]
    authors: Vec<String>,
    badge: Option<String>,
    #[serde(default)]
    media: Vec<LegacyMedia>,
}

impl LegacyResearch {
    fn into_domain(self, sort_order: i32) -> anyhow::Result<Research> {
        Ok(Research {
            title: self.title,
            description: self.description,
            abstract_text: self.abstract_text,
            tags: self.tags,
            year: self.year,
            venue: link(self.venue),
            paper_url: link(self.paper_url),
            code_url: link(self.code_url),
            authors: self.authors,
            badge: link(self.badge),
            sort_order,
            is_published: true,
            media: media(self.media)?,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyProject {
    title: String,
    description: String,
    #[serde(default)]
    tags: Vec<String>,
    status: String,
    year: i32,
    github_url: Option<String>,
    live_url: Option<String>,
    report_url: Option<String>,
    #[serde(default)]
    highlights: Vec<String>,
    badge: Option<String>,
    #[serde(default)]
    media: Vec<LegacyMedia>,
}

impl LegacyProject {
    fn into_domain(self, sort_order: i32) -> anyhow::Result<Project> {
        let status = match self.status.trim().to_ascii_lowercase().as_str() {
            "planned" => ProjectStatus::Planned,
            "in progress" | "in_progress" => ProjectStatus::InProgress,
            "completed" => ProjectStatus::Completed,
            "archived" => ProjectStatus::Archived,
            other => bail!("{}: unknown project status '{other}'", self.title),
        };
        Ok(Project {
            title: self.title,
            description: self.description,
            tags: self.tags,
            status,
            year: self.year,
            github_url: link(self.github_url),
            live_url: link(self.live_url),
            report_url: link(self.report_url),
            highlights: self.highlights,
            badge: link(self.badge),
            sort_order,
            is_published: true,
            media: media(self.media)?,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyExperience {
    role: String,
    company: String,
    location: Option<String>,
    #[serde(rename = "type")]
    employment_type: String,
    start_date: String,
    end_date: String,
    description: String,
    #[serde(default)]
    highlights: Vec<String>,
    #[serde(default)]
    technologies: Vec<String>,
    badge: Option<String>,
    #[serde(default)]
    media: Vec<LegacyMedia>,
}

impl LegacyExperience {
    fn into_domain(self, sort_order: i32) -> anyhow::Result<Experience> {
        let label = format!("{} at {}", self.role, self.company);
        let start_date = month(&self.start_date, "startDate")
            .with_context(|| label.clone())?
            .with_context(|| format!("{label}: startDate is required"))?;
        Ok(Experience {
            role: self.role,
            organization: self.company,
            location: link(self.location),
            employment_type: self.employment_type,
            start_date,
            end_date: month(&self.end_date, "endDate").with_context(|| label.clone())?,
            description: self.description,
            highlights: self.highlights,
            technologies: self.technologies,
            badge: link(self.badge),
            sort_order,
            is_published: true,
            media: media(self.media)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legacy_months() {
        assert_eq!(
            month("Jan 2026", "d").unwrap(),
            NaiveDate::from_ymd_opt(2026, 1, 1)
        );
        assert_eq!(month("Present", "d").unwrap(), None);
        assert!(month("January 2026x", "d").is_err());
    }

    #[test]
    fn drops_placeholder_links() {
        assert_eq!(link(Some("#".into())), None);
        assert_eq!(link(Some("-".into())), None);
        assert_eq!(link(Some("https://x".into())), Some("https://x".into()));
    }
}
