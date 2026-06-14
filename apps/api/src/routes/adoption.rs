//! Adoption signals (external public surveys / rankings).

use axum::extract::State;
use axum::Json;

use rustpulse_core::models::AdoptionSignal;

use crate::error::ApiError;
use crate::AppState;

pub async fn adoption(
    State(state): State<AppState>,
) -> Result<Json<Vec<AdoptionSignal>>, ApiError> {
    let rows = sqlx::query_as::<_, AdoptionSignal>(
        "SELECT * FROM adoption_signals ORDER BY source, metric_name",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows))
}
