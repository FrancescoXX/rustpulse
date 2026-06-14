//! RustPulse API binary entry point.

use anyhow::Context;
use rustpulse_api::{serve, AppState};
use rustpulse_core::db;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    rustpulse_api::init_tracing();

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let pool = db::connect(&database_url)
        .await
        .context("connecting to the database")?;

    serve(AppState { pool }).await
}
