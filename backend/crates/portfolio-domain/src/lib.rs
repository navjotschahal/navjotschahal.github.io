//! Domain layer: what the portfolio *is*, independent of HTTP or SQL.
//!
//! - [`model`]: entities and value types.
//! - [`validation`]: invariants every write must satisfy.
//! - [`repository`]: persistence ports, implemented by `portfolio-persistence`.

pub mod error;
pub mod model;
pub mod repository;
pub mod validation;

pub use error::{DomainError, DomainResult};
