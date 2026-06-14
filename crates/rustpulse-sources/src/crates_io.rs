//! crates.io provider.
//!
//! Loads crate metadata, versions, and download numbers. For the MVP this
//! reads a committed fixture; download *history* is synthesized at ingest
//! time so the fixture only carries current/previous 7-day figures.

use async_trait::async_trait;
use chrono::{Duration, NaiveDate, Utc};
use rustpulse_core::db::Db;
use rustpulse_core::{Error, Result};

use crate::source::{touch_source, wrong_payload, CrateSample, DataSource, SourcePayload};

const SOURCE_NAME: &str = "crates.io";
const SOURCE_URL: &str = "https://crates.io";
const SAMPLE: &str = include_str!("../data/crates.json");

/// Number of weekly download snapshots to synthesize per crate.
const SNAPSHOT_WEEKS: i64 = 8;

pub struct CratesIoSource;

/// One synthesized weekly download snapshot.
struct WeeklySnapshot {
    date: NaiveDate,
    downloads_total: i64,
    downloads_day: i64,
    downloads_7d: i64,
    downloads_30d: i64,
}

/// Build `SNAPSHOT_WEEKS` weekly snapshots ending today.
///
/// Week 0 (today) and week 1 use the crate's exact current/previous 7-day
/// numbers so the trending score is precise; earlier weeks are smoothly
/// back-projected so the charts have a believable shape. This is sample
/// data — clearly labelled as such in the UI.
fn weekly_snapshots(c: &CrateSample) -> Vec<WeeklySnapshot> {
    let today = Utc::now().date_naive();
    let cur7 = c.downloads_7d.max(0);
    let prev7 = c.previous_downloads_7d.max(1);
    // Decline factor when stepping further into the past (clamped so an
    // 8-week projection never runs away).
    let ratio = (prev7 as f64 / cur7.max(1) as f64).clamp(0.6, 1.2);
    let d30_per_d7 = c.downloads_30d as f64 / cur7.max(1) as f64;

    let mut out = Vec::with_capacity(SNAPSHOT_WEEKS as usize);
    let mut downloads_since = 0.0_f64;
    for w in 0..SNAPSHOT_WEEKS {
        let d7 = match w {
            0 => cur7 as f64,
            1 => prev7 as f64,
            _ => prev7 as f64 * ratio.powi((w - 1) as i32),
        };
        let total = (c.downloads_total as f64 - downloads_since).round().max(0.0) as i64;
        out.push(WeeklySnapshot {
            date: today - Duration::days(7 * w),
            downloads_total: total,
            downloads_day: (d7 / 7.0).round() as i64,
            downloads_7d: d7.round() as i64,
            downloads_30d: (d7 * d30_per_d7).round() as i64,
        });
        downloads_since += d7;
    }
    out
}

#[async_trait]
impl DataSource for CratesIoSource {
    fn name(&self) -> &'static str {
        SOURCE_NAME
    }

    async fn fetch(&self) -> Result<SourcePayload> {
        // TODO(live): replace with crates.io ingestion. Options:
        //   - the daily database dump at https://crates.io/data-access
        //   - the JSON API (https://crates.io/api/v1/crates?sort=downloads)
        // Respect the crawler policy (User-Agent with contact) and a polite
        // rate limit. The shape returned here is all `ingest` needs.
        let crates: Vec<CrateSample> = serde_json::from_str(SAMPLE)
            .map_err(|e| Error::Other(format!("parse crates fixture: {e}")))?;
        Ok(SourcePayload::Crates(crates))
    }

    async fn ingest(&self, payload: SourcePayload, db: &Db) -> Result<()> {
        let crates = match payload {
            SourcePayload::Crates(c) => c,
            _ => return Err(wrong_payload(SOURCE_NAME)),
        };

        for c in &crates {
            let crate_id: i64 = sqlx::query_scalar(
                "INSERT INTO crates
                   (name, description, repository, homepage, documentation,
                    downloads_total, updated_at, last_seen_at)
                 VALUES ($1, $2, $3, $4, $5, $6, now(), now())
                 ON CONFLICT (name) DO UPDATE SET
                   description = EXCLUDED.description,
                   repository = EXCLUDED.repository,
                   homepage = EXCLUDED.homepage,
                   documentation = EXCLUDED.documentation,
                   downloads_total = EXCLUDED.downloads_total,
                   updated_at = now(),
                   last_seen_at = now()
                 RETURNING id",
            )
            .bind(c.name.as_str())
            .bind(c.description.as_str())
            .bind(c.repository.as_deref())
            .bind(c.homepage.as_deref())
            .bind(c.documentation.as_deref())
            .bind(c.downloads_total)
            .fetch_one(db)
            .await?;

            for v in &c.versions {
                sqlx::query(
                    "INSERT INTO crate_versions
                       (crate_id, version, published_at, edition, rust_version)
                     VALUES ($1, $2, $3, $4, $5)
                     ON CONFLICT (crate_id, version) DO UPDATE SET
                       published_at = EXCLUDED.published_at,
                       edition = EXCLUDED.edition,
                       rust_version = EXCLUDED.rust_version",
                )
                .bind(crate_id)
                .bind(v.version.as_str())
                .bind(v.published_at)
                .bind(v.edition.as_deref())
                .bind(v.rust_version.as_deref())
                .execute(db)
                .await?;
            }

            for s in weekly_snapshots(c) {
                sqlx::query(
                    "INSERT INTO crate_download_snapshots
                       (crate_id, snapshot_date, downloads_total, downloads_day,
                        downloads_7d, downloads_30d)
                     VALUES ($1, $2, $3, $4, $5, $6)
                     ON CONFLICT (crate_id, snapshot_date) DO UPDATE SET
                       downloads_total = EXCLUDED.downloads_total,
                       downloads_day = EXCLUDED.downloads_day,
                       downloads_7d = EXCLUDED.downloads_7d,
                       downloads_30d = EXCLUDED.downloads_30d",
                )
                .bind(crate_id)
                .bind(s.date)
                .bind(s.downloads_total)
                .bind(s.downloads_day)
                .bind(s.downloads_7d)
                .bind(s.downloads_30d)
                .execute(db)
                .await?;
            }
        }

        touch_source(
            db,
            SOURCE_NAME,
            SOURCE_URL,
            "Crate metadata, versions, and download counts.",
        )
        .await?;
        tracing::info!(count = crates.len(), "ingested crates.io sample");
        Ok(())
    }
}
