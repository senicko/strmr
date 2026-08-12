use std::time::Duration;

use anyhow::{Context, Result};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

/// Connect to Postgres and apply pending SQLx migrations.
///
/// Returns `Ok(None)` when `DATABASE_URL` is unset so the rest of the binary
/// can still run without a database. Once you start issuing queries, make this
/// required.
pub async fn connect_and_migrate() -> Result<Option<PgPool>> {
    let Ok(database_url) = std::env::var("DATABASE_URL") else {
        log::warn!("DATABASE_URL is not set; skipping Postgres");
        return Ok(None);
    };

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&database_url)
        .await
        .context("failed to connect to Postgres")?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("failed to run database migrations")?;

    log::info!("database migrations are up to date");
    Ok(Some(pool))
}
