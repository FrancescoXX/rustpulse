//! Stack Exchange / Stack Overflow provider.
//!
//! Surfaces Stack Overflow Developer Survey signals about Rust as adoption
//! signals. MVP reads a committed fixture of published survey figures.

use async_trait::async_trait;
use rustpulse_core::db::Db;
use rustpulse_core::{Error, Result};

use crate::source::{
    touch_source, upsert_adoption_signals, wrong_payload, AdoptionSample, DataSource, SourcePayload,
};

const SOURCE_NAME: &str = "Stack Overflow / Stack Exchange";
const SOURCE_URL: &str = "https://survey.stackoverflow.co";
const SAMPLE: &str = include_str!("../data/stackexchange.json");

pub struct StackExchangeSource;

#[async_trait]
impl DataSource for StackExchangeSource {
    fn name(&self) -> &'static str {
        SOURCE_NAME
    }

    async fn fetch(&self) -> Result<SourcePayload> {
        // TODO(live): the Stack Exchange API exposes question/tag activity
        // (https://api.stackexchange.com) for the `rust` tag; the annual
        // Developer Survey results are published as downloadable datasets.
        let signals: Vec<AdoptionSample> = serde_json::from_str(SAMPLE)
            .map_err(|e| Error::Other(format!("parse stackexchange fixture: {e}")))?;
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
            "Developer survey and tag-activity signals for Rust.",
        )
        .await?;
        tracing::info!(count = signals.len(), "ingested stackexchange sample");
        Ok(())
    }
}
