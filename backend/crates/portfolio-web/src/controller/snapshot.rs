use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use crate::dto::SnapshotResponse;
use crate::error::ApiError;
use crate::state::AppState;

#[utoipa::path(
    get, path = "/api/v1/snapshot", tag = "snapshot",
    responses((status = 200, description = "All published content in one document", body = SnapshotResponse))
)]
pub async fn get_snapshot(State(state): State<AppState>) -> Result<Json<SnapshotResponse>, ApiError> {
    Ok(Json(state.services.snapshot.build().await?.into()))
}

pub fn public_routes() -> Router<AppState> {
    Router::new().route("/api/v1/snapshot", get(get_snapshot))
}
