//! `portfolio-cli`: operational commands, shipped in the same image as the
//! server. Database commands read the same configuration as the server.

mod healthcheck;
mod legacy;

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Context;
use clap::{Parser, Subcommand};
use portfolio_server::{Settings, telemetry};
use portfolio_service::Services;
use rand::Rng;
use utoipa::OpenApi;

#[derive(Debug, Parser)]
#[command(name = "portfolio-cli", version, about = "Portfolio backend operations")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Apply pending database migrations.
    Migrate,
    /// Import the site's original JSON files (about, research, projects, experience).
    ImportLegacy {
        /// Directory containing about.json, research.json, projects.json, experience.json.
        #[arg(long, default_value = "../src/data")]
        dir: PathBuf,
        /// Delete all existing content first. Without this, import refuses to
        /// run on a non-empty database.
        #[arg(long)]
        replace: bool,
    },
    /// Admin bearer tokens.
    Token {
        #[command(subcommand)]
        command: TokenCommand,
    },
    /// Print the OpenAPI document as JSON.
    Openapi {
        /// Write to this file instead of stdout.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Exit 0 if the API answers /health/live (for container health checks).
    Healthcheck {
        #[arg(long, default_value = "127.0.0.1:8080")]
        addr: String,
        #[arg(long, default_value = "/health/live")]
        path: String,
    },
}

#[derive(Debug, Subcommand)]
enum TokenCommand {
    /// Generate a random token and the hash to configure on the server.
    Generate,
    /// Print the hash of an existing token read from stdin.
    Hash,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Migrate => {
            let settings = load_settings()?;
            let pool = portfolio_persistence::connect(&settings.database).await?;
            portfolio_persistence::migrate(&pool).await?;
            println!("migrations applied");
        }
        Command::ImportLegacy { dir, replace } => {
            let settings = load_settings()?;
            let pool = portfolio_persistence::connect(&settings.database).await?;
            portfolio_persistence::migrate(&pool).await?;
            let services = Arc::new(Services::new(portfolio_persistence::repositories(&pool)));
            let report = legacy::import(&services, &dir, replace).await?;
            println!("{report}");
        }
        Command::Token { command } => match command {
            TokenCommand::Generate => {
                let mut bytes = [0u8; 32];
                rand::rng().fill(&mut bytes);
                let token = hex::encode(bytes);
                println!("Admin token (store it in your password manager; it is shown once):");
                println!("  {token}");
                println!();
                println!("Server setting (safe to keep in the VM's .env):");
                println!("  PORTFOLIO__WEB__ADMIN_TOKEN_SHA256={}", portfolio_web::hash_token(&token));
            }
            TokenCommand::Hash => {
                let mut token = String::new();
                std::io::stdin()
                    .read_line(&mut token)
                    .context("reading token from stdin")?;
                println!("{}", portfolio_web::hash_token(token.trim()));
            }
        },
        Command::Openapi { out } => {
            let json = portfolio_web::ApiDoc::openapi()
                .to_pretty_json()
                .context("serializing OpenAPI")?;
            match out {
                Some(path) => std::fs::write(&path, json + "\n")
                    .with_context(|| format!("writing {}", path.display()))?,
                None => println!("{json}"),
            }
        }
        Command::Healthcheck { addr, path } => {
            healthcheck::check(&addr, &path).await?;
        }
    }
    Ok(())
}

fn load_settings() -> anyhow::Result<Settings> {
    let settings = Settings::load().context("loading configuration")?;
    telemetry::init(&settings.logging);
    Ok(settings)
}
