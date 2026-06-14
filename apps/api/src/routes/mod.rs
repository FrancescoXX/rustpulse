//! Route table.

mod adoption;
mod ai;
mod crates;
mod health;
mod repos;
mod security;
mod sources;
mod summary;

use axum::routing::get;
use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::AppState;

pub(crate) fn router(state: AppState) -> Router {
    // Public, read-only API: allow any origin to GET. The frontend reads
    // server-side over the private network, but this also makes the API
    // usable directly from a browser.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/", get(health::root))
        .route("/api/health", get(health::health))
        .route("/api/summary", get(summary::summary))
        .route("/api/crates", get(crates::list))
        // `trending` is registered before `:name`; matchit prioritises the
        // static segment regardless, but this keeps intent obvious.
        .route("/api/crates/trending", get(crates::trending))
        .route("/api/crates/:name", get(crates::detail))
        .route("/api/repos", get(repos::list))
        .route("/api/security", get(security::security))
        .route("/api/adoption", get(adoption::adoption))
        .route("/api/ai/leaderboard", get(ai::leaderboard))
        .route("/api/sources", get(sources::sources))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
