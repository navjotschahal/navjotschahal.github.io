use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Context;
use axum::Router;
use portfolio_persistence::PgPool;
use portfolio_service::Services;
use portfolio_web::{AdminAuth, AppState, WebConfig, build_router};
use tokio::net::TcpListener;

use crate::settings::Settings;

/// Wires repositories -> services -> controllers. Used by `run` and by the
/// integration tests, so both exercise exactly the same application.
pub fn build_app(pool: &PgPool, web: &WebConfig) -> anyhow::Result<Router> {
    let services = Arc::new(Services::new(portfolio_persistence::repositories(pool)));
    let auth = AdminAuth::from_config(web.admin_token_sha256.as_ref())
        .context("invalid web.admin_token_sha256")?;
    Ok(build_router(AppState::new(services, auth), web))
}

/// Starts the API and serves until SIGTERM / Ctrl-C, then drains in-flight
/// requests and closes the pool.
pub async fn run(settings: Settings) -> anyhow::Result<()> {
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "starting portfolio API");

    let pool = portfolio_persistence::connect(&settings.database)
        .await
        .context("connecting to the database")?;
    if settings.database.run_migrations {
        portfolio_persistence::migrate(&pool)
            .await
            .context("running database migrations")?;
    }

    let app = build_app(&pool, &settings.web)?;

    let addr: SocketAddr = format!("{}:{}", settings.server.host, settings.server.port)
        .parse()
        .context("invalid server.host / server.port")?;
    let listener = TcpListener::bind(addr)
        .await
        .with_context(|| format!("binding {addr}"))?;
    tracing::info!(%addr, "listening");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .context("serving HTTP")?;

    pool.close().await;
    tracing::info!("stopped");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for Ctrl-C");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received, draining requests");
}
