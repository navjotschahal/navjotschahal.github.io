use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::routing::{get, put};
use axum::{Json, Router};
use portfolio_domain::model::Profile;

use crate::dto::{ProfileRequest, ProfileResponse};
use crate::error::{ApiError, ProblemDetails};
use crate::state::AppState;

#[utoipa::path(
    get, path = "/api/v1/profile", tag = "profile",
    responses(
        (status = 200, body = ProfileResponse),
        (status = 404, description = "No profile saved yet", body = ProblemDetails, content_type = "application/problem+json"),
    )
)]
pub async fn get_profile(State(state): State<AppState>) -> Result<Json<ProfileResponse>, ApiError> {
    Ok(Json(state.services.profile.get().await?.into()))
}

#[utoipa::path(
    put, path = "/api/v1/admin/profile", tag = "profile",
    security(("bearer" = [])),
    request_body = ProfileRequest,
    responses(
        (status = 200, body = ProfileResponse),
        (status = 401, body = ProblemDetails, content_type = "application/problem+json"),
        (status = 422, body = ProblemDetails, content_type = "application/problem+json"),
    )
)]
pub async fn save_profile(
    State(state): State<AppState>,
    payload: Result<Json<ProfileRequest>, JsonRejection>,
) -> Result<Json<ProfileResponse>, ApiError> {
    let Json(request) = payload?;
    let profile = Profile::try_from(request)?;
    Ok(Json(state.services.profile.save(profile).await?.into()))
}

pub fn public_routes() -> Router<AppState> {
    Router::new().route("/api/v1/profile", get(get_profile))
}

pub fn admin_routes() -> Router<AppState> {
    Router::new().route("/api/v1/admin/profile", put(save_profile))
}
