//! Layered configuration, like Spring profiles:
//!
//! 1. `config/default.toml`
//! 2. `config/{PORTFOLIO_PROFILE}.toml` (`local` by default; `production` on the VM)
//! 3. Environment variables `PORTFOLIO__<SECTION>__<KEY>`, e.g.
//!    `PORTFOLIO__DATABASE__URL`, `PORTFOLIO__WEB__ADMIN_TOKEN_SHA256`,
//!    `PORTFOLIO__WEB__CORS_ALLOWED_ORIGINS=https://a,https://b`
//!
//! `DATABASE_URL` is accepted as a fallback for `database.url`, since SQLx
//! tooling uses it too. Secrets belong in the environment, never in files.

use config::{Config, ConfigError, Environment, File};
use portfolio_persistence::DatabaseConfig;
use portfolio_web::WebConfig;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub web: WebConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    #[serde(default)]
    pub format: LogFormat,
    /// Default filter when `RUST_LOG` is not set, e.g. `info` or
    /// `info,portfolio_web=debug`.
    #[serde(default = "default_level")]
    pub level: String,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    /// One JSON object per line, for production log collection.
    #[default]
    Json,
    /// Human-readable, for local development.
    Pretty,
}

fn default_level() -> String {
    "info".into()
}

impl Settings {
    /// Loads settings for `PORTFOLIO_PROFILE` from `PORTFOLIO_CONFIG_DIR`
    /// (default `config`, relative to the working directory).
    pub fn load() -> Result<Self, ConfigError> {
        let dir = std::env::var("PORTFOLIO_CONFIG_DIR").unwrap_or_else(|_| "config".into());
        let profile = std::env::var("PORTFOLIO_PROFILE").unwrap_or_else(|_| "local".into());
        Self::load_from(&dir, &profile)
    }

    pub fn load_from(dir: &str, profile: &str) -> Result<Self, ConfigError> {
        let mut builder = Config::builder()
            .add_source(File::with_name(&format!("{dir}/default")))
            .add_source(File::with_name(&format!("{dir}/{profile}")).required(false))
            .add_source(
                Environment::with_prefix("PORTFOLIO")
                    .separator("__")
                    .list_separator(",")
                    .with_list_parse_key("web.cors_allowed_origins")
                    .try_parsing(true),
            );

        if std::env::var_os("PORTFOLIO__DATABASE__URL").is_none()
            && let Ok(url) = std::env::var("DATABASE_URL")
        {
            builder = builder.set_override("database.url", url)?;
        }

        builder.build()?.try_deserialize()
    }
}
