//! Database entity types.
//!
//! Each struct maps to a table from the migrations and derives both
//! [`serde::Serialize`] (so it can be returned as JSON) and
//! [`sqlx::FromRow`] (so it can be loaded straight from a query). Field
//! order and names mirror the columns.

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DataSource {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub description: String,
    pub last_updated_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Crate {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub repository: Option<String>,
    pub homepage: Option<String>,
    pub documentation: Option<String>,
    pub downloads_total: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CrateVersion {
    pub id: i64,
    pub crate_id: i64,
    pub version: String,
    pub published_at: Option<DateTime<Utc>>,
    pub edition: Option<String>,
    pub rust_version: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct CrateDownloadSnapshot {
    pub id: i64,
    pub crate_id: i64,
    pub snapshot_date: NaiveDate,
    pub downloads_total: i64,
    pub downloads_day: i64,
    pub downloads_7d: i64,
    pub downloads_30d: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct GithubRepository {
    pub id: i64,
    pub owner: String,
    pub name: String,
    pub full_name: String,
    pub description: String,
    pub url: String,
    pub language: Option<String>,
    pub stars: i64,
    pub forks: i64,
    pub open_issues: i64,
    pub watchers: i64,
    pub pushed_at: Option<DateTime<Utc>>,
    pub archived: bool,
    pub snapshot_date: NaiveDate,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct RustsecAdvisory {
    pub id: i64,
    pub advisory_id: String,
    pub crate_name: String,
    pub title: String,
    pub description: String,
    pub date: Option<NaiveDate>,
    /// Patched version range, or `None` if there is no fix yet.
    pub patched: Option<String>,
    pub severity: Option<String>,
    pub url: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct AdoptionSignal {
    pub id: i64,
    pub source: String,
    pub metric_name: String,
    pub metric_value: Option<f64>,
    pub metric_label: Option<String>,
    pub date: Option<NaiveDate>,
    pub url: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct AiBenchmarkRun {
    pub id: i64,
    pub model: String,
    pub provider: String,
    pub benchmark_name: String,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub total_tasks: i32,
    pub compile_success_rate: Option<f64>,
    pub test_pass_rate: Option<f64>,
    pub hallucinated_crate_rate: Option<f64>,
    pub cost_usd: Option<f64>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct AiBenchmarkResult {
    pub id: i64,
    pub run_id: i64,
    pub task_name: String,
    pub task_category: String,
    pub passed_compile: bool,
    pub passed_tests: bool,
    pub hallucinated_crates: i32,
    pub used_unsafe: bool,
    pub latency_ms: Option<i64>,
    pub tokens_input: Option<i64>,
    pub tokens_output: Option<i64>,
    pub created_at: DateTime<Utc>,
}
