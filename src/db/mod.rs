//! SQLite connection-pool setup and migration execution.

use std::{str::FromStr, time::Duration};

use anyhow::Result;
use sqlx::{
    SqlitePool,
    migrate::{MigrateError, Migrator},
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Initializes the production database and applies pending migrations.
///
/// # Errors
///
/// Returns an error if connection options cannot be parsed, the pool cannot
/// be created, or a pending migration fails.
pub async fn init(database_url: &str) -> Result<SqlitePool> {
    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(BUSY_TIMEOUT);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    run_migration(&pool).await?;

    Ok(pool)
}

/// Initializes a single-connection in-memory database for tests.
///
/// # Errors
///
/// Returns an error if the in-memory pool cannot be created or migrations fail.
pub async fn init_in_memory() -> Result<SqlitePool> {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")?
        .foreign_keys(true)
        .busy_timeout(BUSY_TIMEOUT);

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await?;

    run_migration(&pool).await?;

    Ok(pool)
}

/// Applies every migration not yet recorded in the database.
///
/// # Errors
///
/// Returns the migration error if any pending migration cannot be applied.
pub async fn run_migration(pool: &SqlitePool) -> Result<(), MigrateError> {
    MIGRATOR.run(pool).await
}
