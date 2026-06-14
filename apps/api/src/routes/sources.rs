//! Data source catalog with last-updated timestamps.

use axum::extract::State;
use axum::Json;

use rustpulse_core::models::DataSource;

use crate::error::ApiError;
use crate::AppState;

pub async fn sources(State(state): State<AppState>) -> Result<Json<Vec<DataSource>>, ApiError> {
    let rows = sqlx::query_as::<_, DataSource>("SELECT * FROM data_sources ORDER BY name")
        .fetch_all(&state.pool)
        .await?;
    Ok(Json(rows))
}
