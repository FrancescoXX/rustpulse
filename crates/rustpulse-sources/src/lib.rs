//! # rustpulse-sources
//!
//! Data source providers. Each provider implements [`DataSource`]: it
//! `fetch`es a payload (from a committed fixture in the MVP, or a live API
//! later) and `ingest`s it into the database with idempotent upserts.
//!
//! The split between `fetch` and `ingest` is the whole point: to go from
//! sample data to live data you only change `fetch`. Look for `TODO(live)`
//! markers in each module for exactly where the upstream call goes.

pub mod adoption;
pub mod crates_io;
pub mod github;
pub mod rustsec;
pub mod source;
pub mod stackexchange;

pub use source::{DataSource, SourcePayload};

/// Every provider, in the order the worker seeds them.
///
/// `crates.io` first (the others reference crate names), then GitHub,
/// RustSec, and the adoption-signal providers.
pub fn all_sources() -> Vec<Box<dyn DataSource + Send + Sync>> {
    vec![
        Box::new(crates_io::CratesIoSource),
        Box::new(github::GithubSource),
        Box::new(rustsec::RustsecSource),
        Box::new(stackexchange::StackExchangeSource),
        Box::new(adoption::AdoptionSource),
    ]
}
