//! Assembles controllers and cross-cutting middleware into the application
//! router (the filter chain, in servlet terms).

use std::time::Duration;

use axum::body::Body;
use axum::http::header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE, RETRY_AFTER, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderValue, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Router, middleware};
use tower::ServiceBuilder;
use tower_governor::GovernorLayer;
use tower_governor::governor::GovernorConfigBuilder;
use tower_governor::key_extractor::SmartIpKeyExtractor;
use tower_governor::GovernorError;
use tower_http::ServiceBuilderExt;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::MakeRequestUuid;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::config::WebConfig;
use crate::controller::{
    documents, experience, health, links, openapi_doc, profile, projects, publications, research,
    snapshot,
};
use crate::error::ProblemDetails;
use crate::security::require_admin;
use crate::state::AppState;

/// Builds the full application. Serve it with
/// `into_make_service_with_connect_info::<SocketAddr>()` so rate limiting can
/// fall back to the peer address.
pub fn build_router(state: AppState, config: &WebConfig) -> Router {
    if !state.auth.is_enabled() {
        tracing::warn!("web.admin_token_sha256 is not set: admin endpoints will reject every request");
    }

    let public_cache = HeaderValue::from_str(&format!(
        "public, max-age={}",
        config.public_cache_max_age_secs
    ))
    .unwrap_or_else(|_| HeaderValue::from_static("no-cache"));

    let public = Router::new()
        .merge(profile::public_routes())
        .merge(snapshot::public_routes())
        .merge(links::public_routes())
        .merge(research::public_routes())
        .merge(projects::public_routes())
        .merge(experience::public_routes())
        .merge(publications::public_routes())
        .merge(documents::public_routes())
        .layer(SetResponseHeaderLayer::if_not_present(CACHE_CONTROL, public_cache));

    let admin = Router::new()
        .merge(profile::admin_routes())
        .merge(links::admin_routes())
        .merge(research::admin_routes())
        .merge(projects::admin_routes())
        .merge(experience::admin_routes())
        .merge(publications::admin_routes())
        .merge(documents::admin_routes())
        .route_layer(middleware::from_fn_with_state(state.clone(), require_admin))
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ));

    let operations = Router::new()
        .merge(health::routes())
        .merge(openapi_doc::routes())
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        ));

    let mut app = Router::new()
        .merge(public)
        .merge(admin)
        .merge(operations)
        .fallback(not_found)
        .with_state(state);

    if config.rate_limit.enabled {
        // Per-client token bucket keyed by the client IP that Caddy reports in
        // X-Forwarded-For. Only trustworthy because the API is reachable solely
        // through Caddy, which overwrites that header for untrusted clients.
        let governor = GovernorConfigBuilder::default()
            .key_extractor(SmartIpKeyExtractor)
            .period(Duration::from_millis(config.rate_limit.replenish_interval_ms.max(1)))
            .burst_size(config.rate_limit.burst.max(1))
            .finish();
        match governor {
            Some(governor) => {
                app = app.layer(GovernorLayer::new(governor).error_handler(rate_limit_response));
            }
            None => tracing::error!("invalid rate limit settings; rate limiting is disabled"),
        }
    }

    // Outermost first: panics -> request id -> tracing -> timeout -> CORS -> body limit.
    app.layer(
        ServiceBuilder::new()
            .layer(CatchPanicLayer::custom(panic_response))
            .set_x_request_id(MakeRequestUuid)
            .layer(
                TraceLayer::new_for_http()
                    .make_span_with(|request: &Request<Body>| {
                        let request_id = request
                            .headers()
                            .get("x-request-id")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("-");
                        // Path only: query strings never reach the logs.
                        tracing::info_span!(
                            "http",
                            method = %request.method(),
                            path = %request.uri().path(),
                            request_id,
                        )
                    })
                    .on_response(DefaultOnResponse::new().level(Level::INFO)),
            )
            .propagate_x_request_id()
            .layer(TimeoutLayer::with_status_code(
                StatusCode::REQUEST_TIMEOUT,
                Duration::from_secs(config.request_timeout_secs),
            ))
            .layer(cors_layer(config))
            .layer(RequestBodyLimitLayer::new(config.body_limit_bytes))
            .layer(SetResponseHeaderLayer::overriding(
                X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            )),
    )
}

fn cors_layer(config: &WebConfig) -> CorsLayer {
    let origins: Vec<HeaderValue> = config
        .cors_allowed_origins
        .iter()
        .filter_map(|origin| match HeaderValue::from_str(origin.trim()) {
            Ok(value) => Some(value),
            Err(_) => {
                tracing::warn!(%origin, "ignoring invalid CORS origin");
                None
            }
        })
        .collect();

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE])
        .max_age(Duration::from_secs(3600))
}

fn rate_limit_response(error: GovernorError) -> Response<Body> {
    match error {
        GovernorError::TooManyRequests { wait_time, .. } => {
            ProblemDetails::new(
                StatusCode::TOO_MANY_REQUESTS,
                Some(format!("Rate limit exceeded; retry in {wait_time}s.")),
            )
            .into_response_with(|response| {
                if let Ok(value) = HeaderValue::from_str(&wait_time.to_string()) {
                    response.headers_mut().insert(RETRY_AFTER, value);
                }
            })
        }
        GovernorError::UnableToExtractKey => {
            tracing::warn!("rate limiter could not determine the client address");
            ProblemDetails::new(StatusCode::BAD_REQUEST, None).into_response()
        }
        GovernorError::Other { code, msg, .. } => ProblemDetails::new(code, msg).into_response(),
    }
}

fn panic_response(_panic: Box<dyn std::any::Any + Send + 'static>) -> Response<Body> {
    // The panic payload may contain data; it is logged by tracing, not returned.
    tracing::error!("request handler panicked");
    ProblemDetails::new(StatusCode::INTERNAL_SERVER_ERROR, None).into_response()
}

async fn not_found() -> impl IntoResponse {
    ProblemDetails::new(StatusCode::NOT_FOUND, Some("No such endpoint.".into()))
}
