//! GitHub provider — top Rust repositories.
//!
//! MVP reads a committed fixture. The live path (`fetch_live`) is written
//! out and compiled so wiring it up later is a small change, but it is not
//! called by the seed.

use async_trait::async_trait;
use chrono::Utc;
use rustpulse_core::db::Db;
use rustpulse_core::{Error, Result};

use crate::source::{touch_source, wrong_payload, DataSource, RepoSample, SourcePayload};

const SOURCE_NAME: &str = "GitHub";
const SOURCE_URL: &str = "https://github.com/topics/rust";
const SAMPLE: &str = include_str!("../data/github.json");

pub struct GithubSource;

#[async_trait]
impl DataSource for GithubSource {
    fn name(&self) -> &'static str {
        SOURCE_NAME
    }

    async fn fetch(&self) -> Result<SourcePayload> {
        // TODO(live): call `fetch_live(std::env::var("GITHUB_TOKEN").ok())`.
        let repos: Vec<RepoSample> = serde_json::from_str(SAMPLE)
            .map_err(|e| Error::Other(format!("parse github fixture: {e}")))?;
        Ok(SourcePayload::Repos(repos))
    }

    async fn ingest(&self, payload: SourcePayload, db: &Db) -> Result<()> {
        let repos = match payload {
            SourcePayload::Repos(r) => r,
            _ => return Err(wrong_payload(SOURCE_NAME)),
        };

        let snapshot_date = Utc::now().date_naive();
        for r in &repos {
            sqlx::query(
                "INSERT INTO github_repositories
                   (owner, name, full_name, description, url, language, stars,
                    forks, open_issues, watchers, pushed_at, archived, snapshot_date)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)
                 ON CONFLICT (full_name) DO UPDATE SET
                   description = EXCLUDED.description,
                   url = EXCLUDED.url,
                   language = EXCLUDED.language,
                   stars = EXCLUDED.stars,
                   forks = EXCLUDED.forks,
                   open_issues = EXCLUDED.open_issues,
                   watchers = EXCLUDED.watchers,
                   pushed_at = EXCLUDED.pushed_at,
                   archived = EXCLUDED.archived,
                   snapshot_date = EXCLUDED.snapshot_date",
            )
            .bind(r.owner.as_str())
            .bind(r.name.as_str())
            .bind(r.full_name.as_str())
            .bind(r.description.as_str())
            .bind(r.url.as_str())
            .bind(r.language.as_deref())
            .bind(r.stars)
            .bind(r.forks)
            .bind(r.open_issues)
            .bind(r.watchers)
            .bind(r.pushed_at)
            .bind(r.archived)
            .bind(snapshot_date)
            .execute(db)
            .await?;
        }

        touch_source(
            db,
            SOURCE_NAME,
            SOURCE_URL,
            "Stars, forks, issues, and activity for top Rust repositories.",
        )
        .await?;
        tracing::info!(count = repos.len(), "ingested github sample");
        Ok(())
    }
}

/// TODO(live): fetch top Rust repositories from the GitHub Search API.
///
/// Pass a token (`GITHUB_TOKEN`) to lift the unauthenticated rate limit.
/// Compiled but unused by the MVP seed — this is the seam for live data.
pub async fn fetch_live(token: Option<&str>) -> Result<Vec<RepoSample>> {
    let client = reqwest::Client::builder()
        .user_agent("rustpulse/0.1 (+https://github.com/rustpulse/rustpulse)")
        .build()
        .map_err(|e| Error::Other(format!("build http client: {e}")))?;

    let mut req = client
        .get("https://api.github.com/search/repositories")
        .header("Accept", "application/vnd.github+json")
        .query(&[
            ("q", "language:rust"),
            ("sort", "stars"),
            ("order", "desc"),
            ("per_page", "25"),
        ]);
    if let Some(token) = token {
        req = req.bearer_auth(token);
    }

    // TODO(live): `let resp = req.send().await?...;` then map the search
    // response items into `RepoSample` and return them.
    let _ = req;
    Err(Error::Other("live GitHub fetch not implemented yet".into()))
}
