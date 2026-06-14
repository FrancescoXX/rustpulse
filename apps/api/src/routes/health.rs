//! Health + root endpoints.

use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::error::ApiError;
use crate::AppState;

/// Friendly root payload (no DB hit).
pub async fn root() -> Json<Value> {
    Json(json!({
        "name": "RustPulse API",
        "description": "Public ecosystem signals for the Rust programming language.",
        "docs": "/api/health, /api/summary, /api/crates, /api/repos, /api/security, /api/adoption, /api/ai/leaderboard, /api/sources",
        "disclaimer": "These numbers are public signals, not a perfect measure of worldwide Rust usage."
    }))
}

/// Health check used by the platform readiness probe — pings the database.
pub async fn health(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    sqlx::query("SELECT 1").execute(&state.pool).await?;
    Ok(Json(json!({ "status": "ok", "database": "ok" })))
}
