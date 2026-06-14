//! Crate endpoints: list (sort/filter/paginate), detail, and trending.

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use rustpulse_core::db::Db;
use rustpulse_core::dto::{CrateDetail, CrateListItem, DownloadPoint, TrendingCrate};
use rustpulse_core::models::{Crate, CrateVersion, GithubRepository, RustsecAdvisory};
use rustpulse_core::scoring::{growth_rate, is_trending_eligible, trending_score};
use rustpulse_core::security::{security_status, SecurityInputs};

use crate::error::ApiError;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct CratesQuery {
    page: Option<i64>,
    per_page: Option<i64>,
    /// One of: name | downloads_total | downloads_7d | downloads_30d | growth.
    sort: Option<String>,
    /// asc | desc (default desc).
    order: Option<String>,
    /// Case-insensitive name search.
    q: Option<String>,
    /// Filter to crates with (or without) a known advisory.
    has_advisory: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CratesPage {
    items: Vec<CrateListItem>,
    page: i64,
    per_page: i64,
    total: i64,
}

#[derive(FromRow)]
struct CrateRow {
    name: String,
    description: String,
    repository: Option<String>,
    downloads_total: i64,
    cur7: i64,
    cur30: i64,
    prev7: i64,
    last_release: Option<DateTime<Utc>>,
    has_advisory: bool,
    has_open_advisory: bool,
    repo_archived: Option<bool>,
}

pub async fn list(
    State(state): State<AppState>,
    Query(q): Query<CratesQuery>,
) -> Result<Json<CratesPage>, ApiError> {
    let page = q.page.unwrap_or(1).max(1);
    let per_page = q.per_page.unwrap_or(25).clamp(1, 100);
    let offset = (page - 1) * per_page;
    let search = q.q.unwrap_or_default();

    let order_dir = match q.order.as_deref() {
        Some("asc") => "ASC",
        _ => "DESC",
    };
    // Whitelisted sort expressions — never interpolate user input directly.
    let sort_expr = match q.sort.as_deref() {
        Some("name") => "c.name",
        Some("downloads_7d") => "cur7",
        Some("downloads_30d") => "cur30",
        Some("growth") => "growth",
        _ => "c.downloads_total",
    };
    let advisory_filter = match q.has_advisory {
        Some(true) => "AND EXISTS (SELECT 1 FROM rustsec_advisories a WHERE a.crate_name = c.name)",
        Some(false) => {
            "AND NOT EXISTS (SELECT 1 FROM rustsec_advisories a WHERE a.crate_name = c.name)"
        }
        None => "",
    };

    let select_sql = format!(
        "SELECT c.name, c.description, c.repository, c.downloads_total,
                COALESCE(cur.downloads_7d, 0)  AS cur7,
                COALESCE(cur.downloads_30d, 0) AS cur30,
                COALESCE(prev.downloads_7d, 0) AS prev7,
                lv.last_release,
                EXISTS (SELECT 1 FROM rustsec_advisories a WHERE a.crate_name = c.name) AS has_advisory,
                EXISTS (SELECT 1 FROM rustsec_advisories a WHERE a.crate_name = c.name AND a.patched IS NULL) AS has_open_advisory,
                gh.archived AS repo_archived,
                (COALESCE(cur.downloads_7d, 0)::float8 / GREATEST(COALESCE(prev.downloads_7d, 0), 1)) AS growth
         FROM crates c
         LEFT JOIN LATERAL (
            SELECT downloads_7d, downloads_30d FROM crate_download_snapshots s
            WHERE s.crate_id = c.id ORDER BY s.snapshot_date DESC LIMIT 1
         ) cur ON true
         LEFT JOIN LATERAL (
            SELECT downloads_7d FROM crate_download_snapshots s
            WHERE s.crate_id = c.id ORDER BY s.snapshot_date DESC OFFSET 1 LIMIT 1
         ) prev ON true
         LEFT JOIN LATERAL (
            SELECT MAX(published_at) AS last_release FROM crate_versions v WHERE v.crate_id = c.id
         ) lv ON true
         LEFT JOIN LATERAL (
            SELECT archived FROM github_repositories g WHERE g.url = c.repository LIMIT 1
         ) gh ON true
         WHERE ($1 = '' OR c.name ILIKE '%' || $1 || '%') {advisory_filter}
         ORDER BY {sort_expr} {order_dir} NULLS LAST, c.downloads_total DESC
         LIMIT $2 OFFSET $3"
    );

    let rows = sqlx::query_as::<_, CrateRow>(&select_sql)
        .bind(&search)
        .bind(per_page)
        .bind(offset)
        .fetch_all(&state.pool)
        .await?;

    let count_sql = format!(
        "SELECT count(*) FROM crates c
         WHERE ($1 = '' OR c.name ILIKE '%' || $1 || '%') {advisory_filter}"
    );
    let total: i64 = sqlx::query_scalar(&count_sql)
        .bind(&search)
        .fetch_one(&state.pool)
        .await?;

    let now = Utc::now();
    let items = rows
        .into_iter()
        .map(|r| CrateListItem {
            growth_rate: growth_rate(r.cur7, r.prev7),
            security_status: security_status(&SecurityInputs {
                has_open_advisory: r.has_open_advisory,
                repo_archived: r.repo_archived,
                days_since_last_release: r.last_release.map(|d| (now - d).num_days()),
            }),
            name: r.name,
            description: r.description,
            downloads_total: r.downloads_total,
            downloads_7d: r.cur7,
            downloads_30d: r.cur30,
            last_release: r.last_release,
            repository: r.repository,
            has_advisory: r.has_advisory,
        })
        .collect();

    Ok(Json(CratesPage {
        items,
        page,
        per_page,
        total,
    }))
}

pub async fn detail(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<CrateDetail>, ApiError> {
    let krate = sqlx::query_as::<_, Crate>("SELECT * FROM crates WHERE name = $1")
        .bind(&name)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("crate '{name}' not found")))?;

    let downloads_trend = sqlx::query_as::<_, DownloadPoint>(
        "SELECT snapshot_date, downloads_total, downloads_day, downloads_7d, downloads_30d
         FROM crate_download_snapshots WHERE crate_id = $1 ORDER BY snapshot_date ASC",
    )
    .bind(krate.id)
    .fetch_all(&state.pool)
    .await?;

    let versions = sqlx::query_as::<_, CrateVersion>(
        "SELECT * FROM crate_versions WHERE crate_id = $1 ORDER BY published_at DESC NULLS LAST",
    )
    .bind(krate.id)
    .fetch_all(&state.pool)
    .await?;

    let github_repo = match &krate.repository {
        Some(repo) => {
            sqlx::query_as::<_, GithubRepository>(
                "SELECT * FROM github_repositories WHERE url = $1 LIMIT 1",
            )
            .bind(repo)
            .fetch_optional(&state.pool)
            .await?
        }
        None => None,
    };

    let advisories = sqlx::query_as::<_, RustsecAdvisory>(
        "SELECT * FROM rustsec_advisories WHERE crate_name = $1 ORDER BY date DESC NULLS LAST",
    )
    .bind(&krate.name)
    .fetch_all(&state.pool)
    .await?;

    let now = Utc::now();
    let last_release = versions.iter().filter_map(|v| v.published_at).max();
    let security_status = security_status(&SecurityInputs {
        has_open_advisory: advisories.iter().any(|a| a.patched.is_none()),
        repo_archived: github_repo.as_ref().map(|r| r.archived),
        days_since_last_release: last_release.map(|d| (now - d).num_days()),
    });

    Ok(Json(CrateDetail {
        krate,
        downloads_trend,
        versions,
        github_repo,
        advisories,
        security_status,
    }))
}

pub async fn trending(State(state): State<AppState>) -> Result<Json<Vec<TrendingCrate>>, ApiError> {
    Ok(Json(trending_rows(&state.pool, 20).await?))
}

#[derive(FromRow)]
struct TrendRow {
    name: String,
    description: String,
    repository: Option<String>,
    cur7: i64,
    prev7: i64,
    cur30: i64,
}

/// Shared trending computation: eligible crates ranked by growth score, then
/// by 7-day downloads. Reused by `/api/summary` (fastest growing) and the
/// trending endpoint.
pub(crate) async fn trending_rows(pool: &Db, limit: usize) -> Result<Vec<TrendingCrate>, ApiError> {
    let rows = sqlx::query_as::<_, TrendRow>(
        "SELECT c.name, c.description, c.repository,
                COALESCE(cur.downloads_7d, 0)  AS cur7,
                COALESCE(prev.downloads_7d, 0) AS prev7,
                COALESCE(cur.downloads_30d, 0) AS cur30
         FROM crates c
         LEFT JOIN LATERAL (
            SELECT downloads_7d, downloads_30d FROM crate_download_snapshots s
            WHERE s.crate_id = c.id ORDER BY s.snapshot_date DESC LIMIT 1
         ) cur ON true
         LEFT JOIN LATERAL (
            SELECT downloads_7d FROM crate_download_snapshots s
            WHERE s.crate_id = c.id ORDER BY s.snapshot_date DESC OFFSET 1 LIMIT 1
         ) prev ON true",
    )
    .fetch_all(pool)
    .await?;

    let mut out: Vec<TrendingCrate> = rows
        .into_iter()
        .filter(|r| is_trending_eligible(r.cur7))
        .map(|r| TrendingCrate {
            growth_score: trending_score(r.cur7, r.prev7),
            growth_rate: growth_rate(r.cur7, r.prev7),
            name: r.name,
            description: r.description,
            downloads_7d: r.cur7,
            previous_downloads_7d: r.prev7,
            downloads_30d: r.cur30,
            repository: r.repository,
        })
        .collect();

    out.sort_by(|a, b| {
        b.growth_score
            .partial_cmp(&a.growth_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.downloads_7d.cmp(&a.downloads_7d))
    });
    out.truncate(limit);
    Ok(out)
}

/// The name of the single fastest-growing eligible crate, if any.
pub(crate) async fn fastest_growing(pool: &Db) -> Result<Option<String>, ApiError> {
    Ok(trending_rows(pool, 1)
        .await?
        .into_iter()
        .next()
        .map(|t| t.name))
}
