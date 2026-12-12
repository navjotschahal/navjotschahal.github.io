//! Entities and value types.
//!
//! Content types (research, projects, ...) are plain data structs. Once stored
//! they are wrapped in [`Entity`], which adds the identity and audit columns,
//! so one generic repository/service works for every content type.

mod document;
mod experience;
mod link;
mod media;
mod profile;
mod project;
mod publication;
mod research;

pub use document::{Document, DocumentKind};
pub use experience::Experience;
pub use link::ProfileLink;
pub use media::{MediaItem, MediaKind};
pub use profile::Profile;
pub use project::{Project, ProjectStatus};
pub use publication::{Publication, PublicationStatus, PublicationType};
pub use research::Research;

use chrono::{DateTime, Utc};

use crate::DomainResult;

pub type Id = i64;

/// A stored record: identity and audit timestamps around the content.
#[derive(Debug, Clone, PartialEq)]
pub struct Entity<T> {
    pub id: Id,
    pub data: T,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Which records a read may see. Public endpoints only see published ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    PublishedOnly,
    All,
}

impl Visibility {
    pub fn includes_unpublished(self) -> bool {
        matches!(self, Self::All)
    }
}

/// Behaviour shared by every content type managed through the generic CRUD
/// service, like a common base class for JPA entities.
pub trait Content: Clone + Send + Sync + 'static {
    /// Human-readable entity name used in errors, e.g. "research".
    const NAME: &'static str;

    /// Checks every invariant; returns all violations at once.
    fn validate(&self) -> DomainResult<()>;

    fn is_published(&self) -> bool;

    fn sort_order(&self) -> i32;
}

/// Error returned when a stored or submitted string is not a known enum value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown {kind} '{value}'")]
pub struct UnknownVariant {
    pub kind: &'static str,
    pub value: String,
}

/// Declares a string-backed enum with stable snake_case codes, used both in
/// the database CHECK constraints and in the API.
macro_rules! string_enum {
    ($(#[$meta:meta])* $name:ident, $kind:literal { $($variant:ident => $code:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $code),+
                }
            }
        }

        impl std::str::FromStr for $name {
            type Err = $crate::model::UnknownVariant;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                match value {
                    $($code => Ok($name::$variant),)+
                    _ => Err($crate::model::UnknownVariant { kind: $kind, value: value.to_owned() }),
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

pub(crate) use string_enum;

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn enum_codes_round_trip() {
        for status in ProjectStatus::ALL {
            assert_eq!(ProjectStatus::from_str(status.as_str()), Ok(*status));
        }
        assert!(ProjectStatus::from_str("In Progress").is_err());
    }
}
