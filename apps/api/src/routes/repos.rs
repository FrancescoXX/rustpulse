//! Top Rust GitHub repositories.

use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;

use rustpulse_core::models::GithubRepository;

use crate::error::ApiError;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct LimitQuery {
    limit: Option<i64>,
}

pub async fn list(
    State(state): State<AppState>,
    Query(q): Query<LimitQuery>,
) -> Result<Json<Vec<GithubRepository>>, ApiError> {
    let limit = q.limit.unwrap_or(20).clamp(1, 100);
    let repos = sqlx::query_as::<_, GithubRepository>(
        "SELECT * FROM github_repositories ORDER BY stars DESC LIMIT $1",
    )
    .bind(limit)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(repos))
}
