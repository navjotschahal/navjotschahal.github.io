use secrecy::SecretString;
use serde::Deserialize;

/// `web.*` settings.
#[derive(Debug, Clone, Deserialize)]
pub struct WebConfig {
    /// Origins allowed to call the API from a browser, e.g.
    /// `https://navjotschahal.github.io`. Empty means no cross-origin access.
    #[serde(default)]
    pub cors_allowed_origins: Vec<String>,
    #[serde(default = "default_request_timeout_secs")]
    pub request_timeout_secs: u64,
    #[serde(default = "default_body_limit_bytes")]
    pub body_limit_bytes: usize,
    /// `Cache-Control: max-age` for public GET responses.
    #[serde(default = "default_public_cache_max_age_secs")]
    pub public_cache_max_age_secs: u32,
    #[serde(default)]
    pub rate_limit: RateLimitConfig,
    /// Hex SHA-256 of the admin bearer token (generate with
    /// `portfolio-cli token generate`). Unset disables every admin endpoint.
    #[serde(default)]
    pub admin_token_sha256: Option<SecretString>,
}

/// Per-client-IP token bucket.
#[derive(Debug, Clone, Deserialize)]
pub struct RateLimitConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// One request is refilled every `replenish_interval_ms` (100 ms = 10/s).
    #[serde(default = "default_replenish_interval_ms")]
    pub replenish_interval_ms: u64,
    /// Requests a client may make in a burst before being throttled.
    #[serde(default = "default_burst")]
    pub burst: u32,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            enabled: default_true(),
            replenish_interval_ms: default_replenish_interval_ms(),
            burst: default_burst(),
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_request_timeout_secs() -> u64 {
    10
}

fn default_body_limit_bytes() -> usize {
    1024 * 1024
}

fn default_public_cache_max_age_secs() -> u32 {
    60
}

fn default_replenish_interval_ms() -> u64 {
    100
}

fn default_burst() -> u32 {
    30
}
