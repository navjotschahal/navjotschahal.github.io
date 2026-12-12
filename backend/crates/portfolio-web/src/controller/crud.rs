//! Generates a REST controller for one content type, the way a generic
//! `AbstractCrudController<T>` would in Spring. Each invocation creates a
//! module with six documented handlers and two routers:
//!
//! | Method | Path                       | Auth   | Handler          |
//! |--------|----------------------------|--------|------------------|
//! | GET    | `{public}`                 | none   | `list_published` |
//! | GET    | `{public}/{id}`            | none   | `get_published`  |
//! | GET    | `{admin}`                  | bearer | `list_all`       |
//! | POST   | `{admin}`                  | bearer | `create`         |
//! | PUT    | `{admin}/{id}`             | bearer | `update`         |
//! | DELETE | `{admin}/{id}`             | bearer | `delete`         |

macro_rules! crud_controller {
    (
        module: $module:ident,
        service: $service:ident,
        domain: $domain:ident,
        request: $request:ident,
        response: $response:ident,
        tag: $tag:tt,
        public: $public:tt,
        public_item: $public_item:tt,
        admin: $admin:tt,
        admin_item: $admin_item:tt $(,)?
    ) => {
        pub mod $module {
            use axum::extract::rejection::{JsonRejection, PathRejection};
            use axum::extract::{Path, State};
            use axum::http::StatusCode;
            use axum::routing::get;
            use axum::{Json, Router};
            use portfolio_domain::model::{$domain, Visibility};

            use crate::dto::{$request, $response};
            use crate::error::{ApiError, ProblemDetails};
            use crate::state::AppState;

            #[utoipa::path(
                get, path = $public, tag = $tag,
                responses((status = 200, description = "Published items, in display order", body = Vec<$response>))
            )]
            pub async fn list_published(
                State(state): State<AppState>,
            ) -> Result<Json<Vec<$response>>, ApiError> {
                let items = state.services.$service.list(Visibility::PublishedOnly).await?;
                Ok(Json(items.into_iter().map($response::from).collect()))
            }

            #[utoipa::path(
                get, path = $public_item, tag = $tag,
                params(("id" = i64, Path, description = "Identifier")),
                responses(
                    (status = 200, body = $response),
                    (status = 404, body = ProblemDetails, content_type = "application/problem+json"),
                )
            )]
            pub async fn get_published(
                State(state): State<AppState>,
                id: Result<Path<i64>, PathRejection>,
            ) -> Result<Json<$response>, ApiError> {
                let Path(id) = id?;
                let item = state.services.$service.get(id, Visibility::PublishedOnly).await?;
                Ok(Json(item.into()))
            }

            #[utoipa::path(
                get, path = $admin, tag = $tag,
                security(("bearer" = [])),
                responses(
                    (status = 200, description = "All items, including unpublished", body = Vec<$response>),
                    (status = 401, body = ProblemDetails, content_type = "application/problem+json"),
                )
            )]
            pub async fn list_all(
                State(state): State<AppState>,
            ) -> Result<Json<Vec<$response>>, ApiError> {
                let items = state.services.$service.list(Visibility::All).await?;
                Ok(Json(items.into_iter().map($response::from).collect()))
            }

            #[utoipa::path(
                post, path = $admin, tag = $tag,
                security(("bearer" = [])),
                request_body = $request,
                responses(
                    (status = 201, body = $response),
                    (status = 400, body = ProblemDetails, content_type = "application/problem+json"),
                    (status = 401, body = ProblemDetails, content_type = "application/problem+json"),
                    (status = 409, body = ProblemDetails, content_type = "application/problem+json"),
                    (status = 422, body = ProblemDetails, content_type = "application/problem+json"),
                )
            )]
            pub async fn create(
                State(state): State<AppState>,
                payload: Result<Json<$request>, JsonRejection>,
            ) -> Result<(StatusCode, Json<$response>), ApiError> {
                let Json(request) = payload?;
                let data = $domain::try_from(request)?;
                let created = state.services.$service.create(data).await?;
                Ok((StatusCode::CREATED, Json(created.into())))
            }

            #[utoipa::path(
                put, path = $admin_item, tag = $tag,
                security(("bearer" = [])),
                params(("id" = i64, Path, description = "Identifier")),
                request_body = $request,
                responses(
                    (status = 200, body = $response),
                    (status = 400, body = ProblemDetails, content_type = "application/problem+json"),
                    (status = 401, body = ProblemDetails, content_type = "application/problem+json"),
                    (status = 404, body = ProblemDetails, content_type = "application/problem+json"),
                    (status = 422, body = ProblemDetails, content_type = "application/problem+json"),
                )
            )]
            pub async fn update(
                State(state): State<AppState>,
                id: Result<Path<i64>, PathRejection>,
                payload: Result<Json<$request>, JsonRejection>,
            ) -> Result<Json<$response>, ApiError> {
                let Path(id) = id?;
                let Json(request) = payload?;
                let data = $domain::try_from(request)?;
                let updated = state.services.$service.update(id, data).await?;
                Ok(Json(updated.into()))
            }

            #[utoipa::path(
                delete, path = $admin_item, tag = $tag,
                security(("bearer" = [])),
                params(("id" = i64, Path, description = "Identifier")),
                responses(
                    (status = 204, description = "Deleted"),
                    (status = 401, body = ProblemDetails, content_type = "application/problem+json"),
                    (status = 404, body = ProblemDetails, content_type = "application/problem+json"),
                )
            )]
            pub async fn delete(
                State(state): State<AppState>,
                id: Result<Path<i64>, PathRejection>,
            ) -> Result<StatusCode, ApiError> {
                let Path(id) = id?;
                state.services.$service.delete(id).await?;
                Ok(StatusCode::NO_CONTENT)
            }

            pub fn public_routes() -> Router<AppState> {
                Router::new()
                    .route($public, get(list_published))
                    .route($public_item, get(get_published))
            }

            pub fn admin_routes() -> Router<AppState> {
                Router::new()
                    .route($admin, get(list_all).post(create))
                    .route($admin_item, axum::routing::put(update).delete(delete))
            }
        }
    };
}

pub(crate) use crud_controller;
