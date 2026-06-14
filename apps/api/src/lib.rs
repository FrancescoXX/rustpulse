//! RustPulse HTTP API.
//!
//! Exposed as a library (so it can be exercised by integration tests) plus a
//! thin `main.rs` binary. All endpoints are read-only JSON, snake_case.

pub mod error;
mod routes;

use std::net::SocketAddr;

use anyhow::Context;
use axum::Router;
use rustpulse_core::db::Db;
use tracing_subscriber::EnvFilter;

/// Shared application state handed to every handler.
#[derive(Clone)]
pub struct AppState {
    pub pool: Db,
}

/// Initialise structured logging. Safe to call once; ignores re-init.
pub fn init_tracing() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,tower_http=warn")),
        )
        .try_init();
}

/// Build the application router (without binding a socket). Useful for tests.
pub fn app(state: AppState) -> Router {
    routes::router(state)
}

/// Bind `0.0.0.0:$PORT` (default 8080) and serve until shutdown.
pub async fn serve(state: AppState) -> anyhow::Result<()> {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let app = app(state);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("binding {addr}"))?;
    tracing::info!(%addr, "RustPulse API listening");
    axum::serve(listener, app).await.context("serving")?;
    Ok(())
}
