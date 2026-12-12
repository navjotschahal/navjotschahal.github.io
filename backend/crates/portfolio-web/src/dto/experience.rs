use chrono::{DateTime, NaiveDate, Utc};
use portfolio_domain::DomainError;
use portfolio_domain::model::{Entity, Experience};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::media::{to_domain, to_dto};
use super::{MediaDto, clean, default_true};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExperienceRequest {
    pub role: String,
    pub company: String,
    pub location: Option<String>,
    /// e.g. "Full-time", "Academic", "Teaching".
    #[serde(rename = "type")]
    pub employment_type: String,
    /// Year and month, `YYYY-MM`.
    #[schema(example = "2025-08")]
    pub start_date: String,
    /// `YYYY-MM`, or null while the role is current.
    #[schema(example = "2026-05")]
    pub end_date: Option<String>,
    pub description: String,
    #[serde(default)]
    pub highlights: Vec<String>,
    #[serde(default)]
    pub technologies: Vec<String>,
    pub badge: Option<String>,
    #[serde(default)]
    pub sort_order: i32,
    #[serde(default = "default_true")]
    pub is_published: bool,
    #[serde(default)]
    pub media: Vec<MediaDto>,
}

/// Parses `YYYY-MM` into the first day of that month.
pub(crate) fn parse_year_month(field: &str, value: &str) -> Result<NaiveDate, DomainError> {
    let value = value.trim();
    if value.len() == 7
        && let Ok(date) = NaiveDate::parse_from_str(&format!("{value}-01"), "%Y-%m-%d")
    {
        return Ok(date);
    }
    Err(DomainError::invalid(field, "must be a year and month, YYYY-MM"))
}

pub(crate) fn format_year_month(date: NaiveDate) -> String {
    date.format("%Y-%m").to_string()
}

impl TryFrom<ExperienceRequest> for Experience {
    type Error = DomainError;

    fn try_from(e: ExperienceRequest) -> Result<Self, Self::Error> {
        let start_date = parse_year_month("startDate", &e.start_date)?;
        let end_date = match clean(e.end_date) {
            Some(end) => Some(parse_year_month("endDate", &end)?),
            None => None,
        };
        Ok(Self {
            role: e.role.trim().to_owned(),
            organization: e.company.trim().to_owned(),
            location: clean(e.location),
            employment_type: e.employment_type.trim().to_owned(),
            start_date,
            end_date,
            description: e.description,
            highlights: e.highlights,
            technologies: e.technologies,
            badge: clean(e.badge),
            sort_order: e.sort_order,
            is_published: e.is_published,
            media: to_domain(e.media),
        })
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExperienceResponse {
    pub id: i64,
    pub role: String,
    pub company: String,
    pub location: Option<String>,
    #[serde(rename = "type")]
    pub employment_type: String,
    #[schema(example = "2025-08")]
    pub start_date: String,
    /// Null while the role is current.
    pub end_date: Option<String>,
    pub description: String,
    pub highlights: Vec<String>,
    pub technologies: Vec<String>,
    pub badge: Option<String>,
    pub sort_order: i32,
    pub is_published: bool,
    pub media: Vec<MediaDto>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Entity<Experience>> for ExperienceResponse {
    fn from(entity: Entity<Experience>) -> Self {
        let e = entity.data;
        Self {
            id: entity.id,
            role: e.role,
            company: e.organization,
            location: e.location,
            employment_type: e.employment_type,
            start_date: format_year_month(e.start_date),
            end_date: e.end_date.map(format_year_month),
            description: e.description,
            highlights: e.highlights,
            technologies: e.technologies,
            badge: e.badge,
            sort_order: e.sort_order,
            is_published: e.is_published,
            media: to_dto(e.media),
            created_at: entity.created_at,
            updated_at: entity.updated_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_year_month() {
        assert_eq!(
            parse_year_month("d", "2025-08").unwrap(),
            NaiveDate::from_ymd_opt(2025, 8, 1).unwrap()
        );
        for bad in ["2025-8", "2025-13", "Aug 2025", "2025-08-01", ""] {
            assert!(parse_year_month("d", bad).is_err(), "{bad}");
        }
    }
}
