//! Adoption-signal provider — public surveys and language rankings.
//!
//! These are manually maintained, public, external signals (TIOBE, RedMonk,
//! the State of Rust survey, …). They are explicitly *not* a measure of
//! exact worldwide usage; the UI labels them as external signals.

use async_trait::async_trait;
use rustpulse_core::db::Db;
use rustpulse_core::{Error, Result};

use crate::source::{
    touch_source, upsert_adoption_signals, wrong_payload, AdoptionSample, DataSource, SourcePayload,
};

const SOURCE_NAME: &str = "Public surveys & rankings";
const SOURCE_URL: &str = "https://www.rust-lang.org/community";
const SAMPLE: &str = include_str!("../data/adoption.json");

pub struct AdoptionSource;

#[async_trait]
impl DataSource for AdoptionSource {
    fn name(&self) -> &'static str {
        SOURCE_NAME
    }

    async fn fetch(&self) -> Result<SourcePayload> {
        // TODO(live): these are maintained by hand from published reports.
        // Update `data/adoption.json` when a new survey/ranking is released.
        let signals: Vec<AdoptionSample> = serde_json::from_str(SAMPLE)
            .map_err(|e| Error::Other(format!("parse adoption fixture: {e}")))?;
        Ok(SourcePayload::Adoption(signals))
    }

    async fn ingest(&self, payload: SourcePayload, db: &Db) -> Result<()> {
        let signals = match payload {
            SourcePayload::Adoption(s) => s,
            _ => return Err(wrong_payload(SOURCE_NAME)),
        };
        upsert_adoption_signals(db, &signals).await?;
        touch_source(
            db,
            SOURCE_NAME,
            SOURCE_URL,
            "External public signals: language surveys and rankings.",
        )
        .await?;
        tracing::info!(count = signals.len(), "ingested adoption sample");
        Ok(())
    }
}
