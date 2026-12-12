//! Web layer: REST controllers, request/response DTOs, error mapping,
//! security and the OpenAPI document.
//!
//! Routes (all JSON):
//! - `GET  /api/v1/{profile,links,research,projects,experience,publications,documents}[/{id}]`
//!   public, published content only
//! - `GET  /api/v1/snapshot`  everything public in one document (frontend build)
//! - `/api/v1/admin/...`      create / update / delete, bearer token required
//! - `GET  /health/live`, `/health/ready`, `/api/v1/openapi.json`

mod config;
mod controller;
mod dto;
mod error;
mod openapi;
mod router;
mod security;
mod state;

pub use config::{RateLimitConfig, WebConfig};
pub use error::ProblemDetails;
pub use openapi::ApiDoc;
pub use router::build_router;
pub use security::{AdminAuth, hash_token};
pub use state::AppState;
