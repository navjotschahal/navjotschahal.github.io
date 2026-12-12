use portfolio_server::{Settings, run, telemetry};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let settings = Settings::load()?;
    telemetry::init(&settings.logging);

    if let Err(error) = run(settings).await {
        tracing::error!(error = format!("{error:#}"), "fatal");
        return Err(error);
    }
    Ok(())
}
