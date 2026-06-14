//! RustPulse worker.
//!
//! A small CLI used by the deploy pipeline and by developers:
//!
//! ```text
//! rustpulse-worker migrate          # apply database migrations
//! rustpulse-worker seed             # apply migrations + load all sample data
//! rustpulse-worker ingest <source>  # run one provider (crates.io, github, ...)
//! ```
//!
//! Today every provider reads committed sample fixtures. Going live means
//! changing each provider's `fetch` — the worker stays the same.

use std::env;

use anyhow::{anyhow, Context, Result};
use rustpulse_core::db;
use rustpulse_sources::{all_sources, DataSource};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let command = env::args().nth(1).unwrap_or_else(|| "help".to_string());
    let database_url = env::var("DATABASE_URL").context("DATABASE_URL must be set")?;

    match command.as_str() {
        "migrate" => {
            let pool = db::connect(&database_url).await?;
            run_migrations(&pool).await?;
            println!("migrations applied");
        }
        "seed" => {
            let pool = db::connect(&database_url).await?;
            run_migrations(&pool).await?;
            seed_all(&pool).await?;
            println!("seed complete");
        }
        "ingest" => {
            let which = env::args()
                .nth(2)
                .ok_or_else(|| anyhow!("usage: rustpulse-worker ingest <source-name>"))?;
            let pool = db::connect(&database_url).await?;
            ingest_one(&pool, &which).await?;
        }
        other => {
            eprintln!("rustpulse-worker: unknown command '{other}'");
            eprintln!("commands: migrate | seed | ingest <source-name>");
            std::process::exit(2);
        }
    }

    Ok(())
}

async fn run_migrations(pool: &db::Db) -> Result<()> {
    sqlx::migrate!("../../migrations")
        .run(pool)
        .await
        .context("running migrations")?;
    Ok(())
}

/// Run every provider's `fetch` + `ingest`, then seed the mocked AI leaderboard.
async fn seed_all(pool: &db::Db) -> Result<()> {
    for source in all_sources() {
        run_source(pool, source.as_ref()).await?;
    }
    rustpulse_ai_bench::seed(pool)
        .await
        .map_err(|e| anyhow!("ai-bench seed: {e}"))?;
    Ok(())
}

/// Run a single named provider (matches `DataSource::name`, case-insensitive,
/// or a short alias like `crates`, `github`, `rustsec`).
async fn ingest_one(pool: &db::Db, which: &str) -> Result<()> {
    let needle = which.to_lowercase();
    let sources = all_sources();
    let found = sources.into_iter().find(|s| {
        let name = s.name().to_lowercase();
        name == needle || name.contains(&needle)
    });
    match found {
        Some(source) => run_source(pool, source.as_ref()).await,
        None => Err(anyhow!("no data source matching '{which}'")),
    }
}

async fn run_source(pool: &db::Db, source: &(dyn DataSource + Send + Sync)) -> Result<()> {
    let payload = source
        .fetch()
        .await
        .map_err(|e| anyhow!("{}: fetch: {e}", source.name()))?;
    source
        .ingest(payload, pool)
        .await
        .map_err(|e| anyhow!("{}: ingest: {e}", source.name()))?;
    tracing::info!(source = source.name(), "ingested");
    Ok(())
}
