//! Request and response DTOs: the API's public contract, kept separate from
//! domain types so the database or domain can change without breaking
//! clients. JSON uses camelCase; enums use snake_case codes.
//!
//! Requests reject unknown fields, so a typo fails loudly instead of being
//! silently ignored.

mod document;
mod experience;
mod health;
mod link;
mod media;
mod profile;
mod project;
mod publication;
mod research;
mod snapshot;

pub use document::{DocumentRequest, DocumentResponse};
pub use experience::{ExperienceRequest, ExperienceResponse};
pub use health::HealthResponse;
pub use link::{LinkRequest, LinkResponse};
pub use media::MediaDto;
pub use profile::{ProfileRequest, ProfileResponse};
pub use project::{ProjectRequest, ProjectResponse};
pub use publication::{PublicationRequest, PublicationResponse};
pub use research::{ResearchRequest, ResearchResponse};
pub use snapshot::SnapshotResponse;

/// Declares an API enum mirroring a domain enum of the same name, with
/// conversions both ways. Variants serialize as snake_case, matching the
/// domain's stored codes.
macro_rules! api_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
        #[serde(rename_all = "snake_case")]
        pub enum $name {
            $($variant),+
        }

        impl From<$name> for portfolio_domain::model::$name {
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => Self::$variant),+
                }
            }
        }

        impl From<portfolio_domain::model::$name> for $name {
            fn from(value: portfolio_domain::model::$name) -> Self {
                match value {
                    $(portfolio_domain::model::$name::$variant => Self::$variant),+
                }
            }
        }
    };
}

pub(crate) use api_enum;

/// Trims optional text and treats blank strings as absent.
pub(crate) fn clean(value: Option<String>) -> Option<String> {
    value.and_then(|v| {
        let trimmed = v.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

pub(crate) fn default_true() -> bool {
    true
}
