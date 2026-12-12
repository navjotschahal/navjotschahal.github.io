use secrecy::SecretString;
use serde::Deserialize;

/// `database.*` settings. The URL holds the password, so it is a secret: it
/// is never logged and only comes from the environment in production
/// (`PORTFOLIO__DATABASE__URL`).
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: SecretString,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
    #[serde(default = "default_min_connections")]
    pub min_connections: u32,
    #[serde(default = "default_acquire_timeout_secs")]
    pub acquire_timeout_secs: u64,
    /// Apply pending migrations at startup.
    #[serde(default)]
    pub run_migrations: bool,
    /// How long startup keeps retrying the first connection (the database VM
    /// may still be booting).
    #[serde(default = "default_connect_retry_secs")]
    pub connect_retry_secs: u64,
}

fn default_max_connections() -> u32 {
    10
}

fn default_min_connections() -> u32 {
    1
}

fn default_acquire_timeout_secs() -> u64 {
    5
}

fn default_connect_retry_secs() -> u64 {
    60
}
