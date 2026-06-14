//! HTTP-level integration tests.
//!
//! These require a reachable Postgres (`DATABASE_URL`). When it is not set
//! they no-op, so `cargo test` stays green in environments without a DB
//! (e.g. a CI lint job). On the dev container, where `DATABASE_URL` is wired,
//! they exercise the real endpoints.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use rustpulse_api::{app, AppState};
use rustpulse_core::db;
use tower::ServiceExt; // for `oneshot`

async fn test_state() -> Option<AppState> {
    let url = std::env::var("DATABASE_URL").ok()?;
    let pool = db::connect(&url).await.ok()?;
    // Make sure the schema exists; ignore the result so a partially-set-up
    // environment still lets the test decide via the request itself.
    let _ = sqlx::migrate!("../../migrations").run(&pool).await;
    Some(AppState { pool })
}

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let Some(state) = test_state().await else {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    };
    let response = app(state)
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn summary_endpoint_returns_ok() {
    let Some(state) = test_state().await else {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    };
    let response = app(state)
        .oneshot(
            Request::builder()
                .uri("/api/summary")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn unknown_crate_returns_404() {
    let Some(state) = test_state().await else {
        eprintln!("skipping: DATABASE_URL not set");
        return;
    };
    let response = app(state)
        .oneshot(
            Request::builder()
                .uri("/api/crates/this-crate-does-not-exist-xyz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
