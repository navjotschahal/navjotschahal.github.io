use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use portfolio_service::HealthStatus;

use crate::dto::HealthResponse;
use crate::state::AppState;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[utoipa::path(
    get, path = "/health/live", tag = "health",
    responses((status = 200, description = "The process is running", body = HealthResponse))
)]
pub async fn live() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "UP",
        version: VERSION,
    })
}

#[utoipa::path(
    get, path = "/health/ready", tag = "health",
    responses(
        (status = 200, description = "Ready to serve traffic", body = HealthResponse),
        (status = 503, description = "Database unreachable", body = HealthResponse),
    )
)]
pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    match state.services.health.readiness().await {
        HealthStatus::Up => (
            StatusCode::OK,
            Json(HealthResponse {
                status: "UP",
                version: VERSION,
            }),
        ),
        HealthStatus::Down => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthResponse {
                status: "DOWN",
                version: VERSION,
            }),
        ),
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
}
