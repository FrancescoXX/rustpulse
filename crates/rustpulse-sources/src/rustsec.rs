//! RustSec provider — security advisories for crates.
//!
//! MVP reads a committed fixture. The live path would clone or pull the
//! RustSec advisory database (a git repo of TOML files).

use async_trait::async_trait;
use rustpulse_core::db::Db;
use rustpulse_core::{Error, Result};

use crate::source::{touch_source, wrong_payload, AdvisorySample, DataSource, SourcePayload};

const SOURCE_NAME: &str = "RustSec";
const SOURCE_URL: &str = "https://rustsec.org";
const SAMPLE: &str = include_str!("../data/rustsec.json");

pub struct RustsecSource;

#[async_trait]
impl DataSource for RustsecSource {
    fn name(&self) -> &'static str {
        SOURCE_NAME
    }

    async fn fetch(&self) -> Result<SourcePayload> {
        // TODO(live): pull the advisory DB from
        // https://github.com/rustsec/advisory-db (git clone / sparse fetch),
        // parse the per-advisory TOML, and map into `AdvisorySample`.
        let advisories: Vec<AdvisorySample> = serde_json::from_str(SAMPLE)
            .map_err(|e| Error::Other(format!("parse rustsec fixture: {e}")))?;
        Ok(SourcePayload::Advisories(advisories))
    }

    async fn ingest(&self, payload: SourcePayload, db: &Db) -> Result<()> {
        let advisories = match payload {
            SourcePayload::Advisories(a) => a,
            _ => return Err(wrong_payload(SOURCE_NAME)),
        };

        for a in &advisories {
            sqlx::query(
                "INSERT INTO rustsec_advisories
                   (advisory_id, crate_name, title, description, date, patched, severity, url)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                 ON CONFLICT (advisory_id) DO UPDATE SET
                   crate_name = EXCLUDED.crate_name,
                   title = EXCLUDED.title,
                   description = EXCLUDED.description,
                   date = EXCLUDED.date,
                   patched = EXCLUDED.patched,
                   severity = EXCLUDED.severity,
                   url = EXCLUDED.url",
            )
            .bind(a.advisory_id.as_str())
            .bind(a.crate_name.as_str())
            .bind(a.title.as_str())
            .bind(a.description.as_str())
            .bind(a.date)
            .bind(a.patched.as_deref())
            .bind(a.severity.as_deref())
            .bind(a.url.as_deref())
            .execute(db)
            .await?;
        }

        touch_source(
            db,
            SOURCE_NAME,
            SOURCE_URL,
            "Security advisories for Rust crates.",
        )
        .await?;
        tracing::info!(count = advisories.len(), "ingested rustsec sample");
        Ok(())
    }
}
