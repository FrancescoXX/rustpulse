//! Homepage summary metrics.

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Utc};

use rustpulse_core::dto::Summary;

use super::crates::fastest_growing;
use crate::error::ApiError;
use crate::AppState;

pub async fn summary(State(state): State<AppState>) -> Result<Json<Summary>, ApiError> {
    let pool = &state.pool;

    let total_crates: i64 = sqlx::query_scalar("SELECT count(*) FROM crates")
        .fetch_one(pool)
        .await?;

    // Sum the latest 30-day downloads across all tracked crates.
    let downloads_30d: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(downloads_30d), 0)::bigint FROM (
            SELECT DISTINCT ON (crate_id) downloads_30d
            FROM crate_download_snapshots
            ORDER BY crate_id, snapshot_date DESC
         ) latest",
    )
    .fetch_one(pool)
    .await?;

    // Crates that shipped a release in the last 7 days.
    let new_crates_7d: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT crate_id) FROM crate_versions
         WHERE published_at >= now() - interval '7 days'",
    )
    .fetch_one(pool)
    .await?;

    let open_advisories: i64 =
        sqlx::query_scalar("SELECT count(*) FROM rustsec_advisories WHERE patched IS NULL")
            .fetch_one(pool)
            .await?;

    let ai_benchmark_leader: Option<String> = sqlx::query_scalar(
        "SELECT model FROM ai_benchmark_runs
         ORDER BY compile_success_rate DESC NULLS LAST, test_pass_rate DESC NULLS LAST
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;

    let last_updated_at: Option<DateTime<Utc>> =
        sqlx::query_scalar("SELECT MAX(last_updated_at) FROM data_sources")
            .fetch_one(pool)
            .await?;

    let fastest_growing_crate = fastest_growing(pool).await?;

    Ok(Json(Summary {
        total_crates,
        downloads_30d,
        new_crates_7d,
        fastest_growing_crate,
        open_advisories,
        ai_benchmark_leader,
        last_updated_at,
    }))
}
