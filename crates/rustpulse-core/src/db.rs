//! Database pool helpers.

use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;

/// The shared connection pool type used across the app.
pub type Db = PgPool;

/// Create a Postgres connection pool from a `DATABASE_URL`.
///
/// The URL is read from the environment by the caller so nothing here is
/// hardcoded. On Zerops it is wired from the `db` service's connection
/// string; locally it points at the `db` container from docker-compose.
pub async fn connect(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(10))
        .connect(database_url)
        .await
}
