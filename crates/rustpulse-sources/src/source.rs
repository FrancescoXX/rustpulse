//! The [`DataSource`] trait, the payload types, and shared ingest helpers.

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use rustpulse_core::db::Db;
use rustpulse_core::{Error, Result};
use serde::Deserialize;

/// A source of public ecosystem data.
///
/// Implementors fetch a payload and ingest it. For the MVP `fetch` reads a
/// committed JSON fixture; the live path (a `TODO(live)` in each module)
/// would call the upstream API. `ingest` is identical either way.
#[async_trait]
pub trait DataSource {
    /// Stable identifier, also used as the `data_sources.name` key.
    fn name(&self) -> &'static str;

    /// Produce a payload (fixture-backed in the MVP).
    async fn fetch(&self) -> Result<SourcePayload>;

    /// Persist a payload with idempotent upserts and stamp source freshness.
    async fn ingest(&self, payload: SourcePayload, db: &Db) -> Result<()>;
}

/// The union of payloads providers can produce.
#[derive(Debug, Clone)]
pub enum SourcePayload {
    Crates(Vec<CrateSample>),
    Repos(Vec<RepoSample>),
    Advisories(Vec<AdvisorySample>),
    Adoption(Vec<AdoptionSample>),
}

/// Raw crate record from a fixture. Download history is synthesized at
/// ingest time from the current/previous 7-day numbers (see `crates_io`),
/// so fixtures stay small.
#[derive(Debug, Clone, Deserialize)]
pub struct CrateSample {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub repository: Option<String>,
    pub homepage: Option<String>,
    pub documentation: Option<String>,
    pub downloads_total: i64,
    pub downloads_7d: i64,
    pub previous_downloads_7d: i64,
    pub downloads_30d: i64,
    #[serde(default)]
    pub versions: Vec<VersionSample>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VersionSample {
    pub version: String,
    pub published_at: DateTime<Utc>,
    pub edition: Option<String>,
    pub rust_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RepoSample {
    pub owner: String,
    pub name: String,
    pub full_name: String,
    #[serde(default)]
    pub description: String,
    pub url: String,
    pub language: Option<String>,
    pub stars: i64,
    pub forks: i64,
    pub open_issues: i64,
    pub watchers: i64,
    pub pushed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub archived: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdvisorySample {
    pub advisory_id: String,
    pub crate_name: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub date: Option<NaiveDate>,
    pub patched: Option<String>,
    pub severity: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdoptionSample {
    pub source: String,
    pub metric_name: String,
    pub metric_value: Option<f64>,
    pub metric_label: Option<String>,
    pub date: Option<NaiveDate>,
    pub url: Option<String>,
    pub notes: Option<String>,
}

/// Upsert the `data_sources` catalog row for a provider and stamp it as
/// freshly updated. Every provider calls this at the end of `ingest` so the
/// UI can show an accurate "last updated" per source.
pub async fn touch_source(db: &Db, name: &str, url: &str, description: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO data_sources (name, url, description, last_updated_at)
         VALUES ($1, $2, $3, now())
         ON CONFLICT (name) DO UPDATE
           SET url = EXCLUDED.url,
               description = EXCLUDED.description,
               last_updated_at = now()",
    )
    .bind(name)
    .bind(url)
    .bind(description)
    .execute(db)
    .await?;
    Ok(())
}

/// Shared upsert for adoption signals (used by the survey and Stack Exchange
/// providers). Keyed on `(source, metric_name)` so re-seeding is idempotent.
pub async fn upsert_adoption_signals(db: &Db, signals: &[AdoptionSample]) -> Result<()> {
    for s in signals {
        sqlx::query(
            "INSERT INTO adoption_signals
               (source, metric_name, metric_value, metric_label, date, url, notes)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (source, metric_name) DO UPDATE SET
               metric_value = EXCLUDED.metric_value,
               metric_label = EXCLUDED.metric_label,
               date = EXCLUDED.date,
               url = EXCLUDED.url,
               notes = EXCLUDED.notes",
        )
        .bind(s.source.as_str())
        .bind(s.metric_name.as_str())
        .bind(s.metric_value)
        .bind(s.metric_label.as_deref())
        .bind(s.date)
        .bind(s.url.as_deref())
        .bind(s.notes.as_deref())
        .execute(db)
        .await?;
    }
    Ok(())
}

/// Helper for providers to assert they received the payload variant they
/// expect.
pub(crate) fn wrong_payload(provider: &str) -> Error {
    Error::Other(format!("{provider}: received the wrong payload variant"))
}
