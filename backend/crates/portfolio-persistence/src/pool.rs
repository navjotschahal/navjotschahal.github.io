use std::time::{Duration, Instant};

use secrecy::ExposeSecret;
use sqlx::PgPool;
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::PgPoolOptions;

use crate::DatabaseConfig;

/// Migrations from `database/migrations`, embedded into the binary at compile
/// time so a deployed image always carries the schema it was built against.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../../database/migrations");

/// Opens the connection pool, retrying for `connect_retry_secs` so the API can
/// start before the database VM is reachable.
pub async fn connect(config: &DatabaseConfig) -> Result<PgPool, sqlx::Error> {
    let options = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(Duration::from_secs(config.acquire_timeout_secs));

    let deadline = Instant::now() + Duration::from_secs(config.connect_retry_secs);
    let mut delay = Duration::from_millis(500);
    loop {
        match options
            .clone()
            .connect(config.url.expose_secret())
            .await
        {
            Ok(pool) => return Ok(pool),
            Err(error) if Instant::now() + delay < deadline => {
                tracing::warn!(%error, retry_in_ms = delay.as_millis(), "database not reachable yet");
                tokio::time::sleep(delay).await;
                delay = (delay * 2).min(Duration::from_secs(5));
            }
            Err(error) => return Err(error),
        }
    }
}

pub async fn migrate(pool: &PgPool) -> Result<(), MigrateError> {
    MIGRATOR.run(pool).await?;
    tracing::info!(
        migrations = MIGRATOR.iter().count(),
        "database schema is up to date"
    );
    Ok(())
}

