//! One error type for every controller, rendered as RFC 9457 problem details
//! (`application/problem+json`). The equivalent of a Spring
//! `@ControllerAdvice` with `ProblemDetail` responses.

use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use portfolio_domain::DomainError;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProblemDetails {
    /// Problem type URI; `about:blank` means "see `title`".
    #[serde(rename = "type")]
    pub type_uri: String,
    pub title: String,
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Field-level validation errors.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<FieldErrorDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FieldErrorDto {
    pub field: String,
    pub message: String,
}

impl ProblemDetails {
    pub fn new(status: StatusCode, detail: Option<String>) -> Self {
        Self {
            type_uri: "about:blank".into(),
            title: status.canonical_reason().unwrap_or("Error").into(),
            status: status.as_u16(),
            detail,
            errors: Vec::new(),
        }
    }

    pub fn into_response_with(self, extra: impl FnOnce(&mut Response)) -> Response {
        let status = StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let mut response = (status, axum::Json(self)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        extra(&mut response);
        response
    }
}

impl IntoResponse for ProblemDetails {
    fn into_response(self) -> Response {
        self.into_response_with(|_| {})
    }
}

#[derive(Debug)]
pub enum ApiError {
    Domain(DomainError),
    BadRequest { status: StatusCode, detail: String },
    Unauthorized,
}

impl From<DomainError> for ApiError {
    fn from(error: DomainError) -> Self {
        Self::Domain(error)
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::BadRequest {
            status: rejection.status(),
            detail: rejection.body_text(),
        }
    }
}

impl From<PathRejection> for ApiError {
    fn from(rejection: PathRejection) -> Self {
        Self::BadRequest {
            status: StatusCode::BAD_REQUEST,
            detail: rejection.body_text(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::Domain(DomainError::NotFound { entity, id }) => {
                ProblemDetails::new(StatusCode::NOT_FOUND, Some(format!("{entity} {id} not found")))
                    .into_response()
            }
            Self::Domain(DomainError::Validation(errors)) => {
                let mut problem = ProblemDetails::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Some("The request contains invalid fields.".into()),
                );
                problem.errors = errors
                    .into_iter()
                    .map(|e| FieldErrorDto {
                        field: e.field,
                        message: e.message,
                    })
                    .collect();
                problem.into_response()
            }
            Self::Domain(DomainError::Conflict(detail)) => {
                ProblemDetails::new(StatusCode::CONFLICT, Some(detail)).into_response()
            }
            Self::Domain(error @ DomainError::Repository(_)) => {
                // Log the cause; never send storage details to the client.
                tracing::error!(error = %error, "request failed");
                ProblemDetails::new(StatusCode::INTERNAL_SERVER_ERROR, None).into_response()
            }
            Self::BadRequest { status, detail } => {
                ProblemDetails::new(status, Some(detail)).into_response()
            }
            Self::Unauthorized => ProblemDetails::new(
                StatusCode::UNAUTHORIZED,
                Some("A valid bearer token is required.".into()),
            )
            .into_response_with(|response| {
                response
                    .headers_mut()
                    .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
            }),
        }
    }
}
