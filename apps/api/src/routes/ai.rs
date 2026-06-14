//! AI Rust benchmark leaderboard (mocked).

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Utc};
use sqlx::FromRow;

use rustpulse_core::dto::{AiLeaderboard, AiLeaderboardRow, AI_BENCHMARK_CATEGORIES};

use crate::error::ApiError;
use crate::AppState;

#[derive(FromRow)]
struct LeaderboardRow {
    model: String,
    provider: String,
    benchmark_name: String,
    compile_success_rate: Option<f64>,
    test_pass_rate: Option<f64>,
    hallucinated_crate_rate: Option<f64>,
    cost_usd: Option<f64>,
    last_run: Option<DateTime<Utc>>,
    unsafe_usage_rate: Option<f64>,
    avg_latency_ms: Option<f64>,
}

pub async fn leaderboard(State(state): State<AppState>) -> Result<Json<AiLeaderboard>, ApiError> {
    // Rates come from the run; unsafe-usage and average latency are aggregated
    // from the per-task results.
    let rows = sqlx::query_as::<_, LeaderboardRow>(
        "SELECT r.model, r.provider, r.benchmark_name,
                r.compile_success_rate, r.test_pass_rate, r.hallucinated_crate_rate, r.cost_usd,
                r.completed_at AS last_run,
                AVG(CASE WHEN res.used_unsafe THEN 1.0 ELSE 0.0 END)::float8 AS unsafe_usage_rate,
                AVG(res.latency_ms)::float8 AS avg_latency_ms
         FROM ai_benchmark_runs r
         LEFT JOIN ai_benchmark_results res ON res.run_id = r.id
         GROUP BY r.id
         ORDER BY r.compile_success_rate DESC NULLS LAST, r.test_pass_rate DESC NULLS LAST",
    )
    .fetch_all(&state.pool)
    .await?;

    let leaderboard = rows
        .into_iter()
        .map(|r| AiLeaderboardRow {
            model: r.model,
            provider: r.provider,
            benchmark_name: r.benchmark_name,
            compile_success_rate: r.compile_success_rate,
            test_pass_rate: r.test_pass_rate,
            hallucinated_crate_rate: r.hallucinated_crate_rate,
            unsafe_usage_rate: r.unsafe_usage_rate,
            avg_latency_ms: r.avg_latency_ms,
            cost_usd: r.cost_usd,
            last_run: r.last_run,
        })
        .collect();

    Ok(Json(AiLeaderboard {
        leaderboard,
        categories: AI_BENCHMARK_CATEGORIES.to_vec(),
        is_mocked: true,
    }))
}
