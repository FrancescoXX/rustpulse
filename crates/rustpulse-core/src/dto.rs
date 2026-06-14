//! API response shapes (data transfer objects).
//!
//! These are the JSON contracts the frontend consumes. They are composed
//! from one or more entities plus computed fields (growth, security status).
//! Keeping them here keeps the API contract in one readable place.

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;

use crate::models::{
    Crate, CrateVersion, DataSource, GithubRepository, RustsecAdvisory,
};
use crate::security::SecurityStatus;

/// Homepage summary metrics. Every number here is a public signal, not an
/// exact measure of worldwide Rust usage.
#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub total_crates: i64,
    pub downloads_30d: i64,
    pub new_crates_7d: i64,
    pub fastest_growing_crate: Option<String>,
    pub open_advisories: i64,
    pub ai_benchmark_leader: Option<String>,
    pub last_updated_at: Option<DateTime<Utc>>,
}

/// One row in the crates table / `/api/crates`.
#[derive(Debug, Clone, Serialize)]
pub struct CrateListItem {
    pub name: String,
    pub description: String,
    pub downloads_total: i64,
    pub downloads_7d: i64,
    pub downloads_30d: i64,
    /// Fractional growth vs the previous 7-day window (e.g. 0.25 == +25%).
    pub growth_rate: f64,
    pub last_release: Option<DateTime<Utc>>,
    pub repository: Option<String>,
    pub has_advisory: bool,
    pub security_status: SecurityStatus,
}

/// A point on a downloads-over-time chart.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct DownloadPoint {
    pub snapshot_date: NaiveDate,
    pub downloads_total: i64,
    pub downloads_day: i64,
    pub downloads_7d: i64,
    pub downloads_30d: i64,
}

/// Full crate detail returned by `/api/crates/:name`.
#[derive(Debug, Clone, Serialize)]
pub struct CrateDetail {
    #[serde(rename = "crate")]
    pub krate: Crate,
    pub downloads_trend: Vec<DownloadPoint>,
    pub versions: Vec<CrateVersion>,
    pub github_repo: Option<GithubRepository>,
    pub advisories: Vec<RustsecAdvisory>,
    pub security_status: SecurityStatus,
}

/// One row in `/api/crates/trending`.
#[derive(Debug, Clone, Serialize)]
pub struct TrendingCrate {
    pub name: String,
    pub description: String,
    pub downloads_7d: i64,
    pub previous_downloads_7d: i64,
    pub downloads_30d: i64,
    /// `downloads_7d / max(previous_downloads_7d, 1)`.
    pub growth_score: f64,
    /// Fractional growth (e.g. 0.4 == +40%).
    pub growth_rate: f64,
    pub repository: Option<String>,
}

/// Aggregate + recent advisories for `/api/security`.
#[derive(Debug, Clone, Serialize)]
pub struct SecuritySummary {
    pub total_advisories: i64,
    pub open_advisories: i64,
    pub patched_advisories: i64,
    pub recent: Vec<RustsecAdvisory>,
}

/// One row in the AI benchmark leaderboard.
#[derive(Debug, Clone, Serialize)]
pub struct AiLeaderboardRow {
    pub model: String,
    pub provider: String,
    pub benchmark_name: String,
    pub compile_success_rate: Option<f64>,
    pub test_pass_rate: Option<f64>,
    pub hallucinated_crate_rate: Option<f64>,
    pub unsafe_usage_rate: Option<f64>,
    pub avg_latency_ms: Option<f64>,
    pub cost_usd: Option<f64>,
    pub last_run: Option<DateTime<Utc>>,
}

/// `/api/ai/leaderboard` payload. The leaderboard is mocked for now; the
/// `categories` describe what the benchmark will eventually measure.
#[derive(Debug, Clone, Serialize)]
pub struct AiLeaderboard {
    pub leaderboard: Vec<AiLeaderboardRow>,
    pub categories: Vec<&'static str>,
    pub is_mocked: bool,
}

/// The benchmark task categories displayed on the `/ai` page.
pub const AI_BENCHMARK_CATEGORIES: &[&str] = &[
    "Generate Rust function from prompt",
    "Fix compiler error",
    "Pass cargo test",
    "Avoid hallucinated crates",
    "Explain borrow checker issue",
    "Refactor sync code to async",
    "Use crates correctly",
    "RAG with docs vs no RAG",
];

/// Wrapper that stamps a payload with its source and freshness, so the UI
/// can always show "Source: X · Updated: Y".
#[derive(Debug, Clone, Serialize)]
pub struct Sourced<T> {
    pub data: T,
    pub sources: Vec<DataSource>,
    pub last_updated_at: Option<DateTime<Utc>>,
}
