use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    /// `UP` or `DOWN`, as in Spring Boot Actuator.
    #[schema(example = "UP")]
    pub status: &'static str,
    pub version: &'static str,
}
