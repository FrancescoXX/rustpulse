//! RustSec advisory summary.

use axum::extract::State;
use axum::Json;

use rustpulse_core::dto::SecuritySummary;
use rustpulse_core::models::RustsecAdvisory;

use crate::error::ApiError;
use crate::AppState;

pub async fn security(State(state): State<AppState>) -> Result<Json<SecuritySummary>, ApiError> {
    let pool = &state.pool;

    let total_advisories: i64 = sqlx::query_scalar("SELECT count(*) FROM rustsec_advisories")
        .fetch_one(pool)
        .await?;
    let open_advisories: i64 =
        sqlx::query_scalar("SELECT count(*) FROM rustsec_advisories WHERE patched IS NULL")
            .fetch_one(pool)
            .await?;

    let recent = sqlx::query_as::<_, RustsecAdvisory>(
        "SELECT * FROM rustsec_advisories ORDER BY date DESC NULLS LAST, id DESC LIMIT 20",
    )
    .fetch_all(pool)
    .await?;

    Ok(Json(SecuritySummary {
        total_advisories,
        open_advisories,
        patched_advisories: total_advisories - open_advisories,
        recent,
    }))
}
