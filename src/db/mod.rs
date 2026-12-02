//! SQLite connection-pool setup and migration execution.

use std::{
    fs,
    path::Path,
    str::FromStr,
    time::Duration,
};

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
/// Creates the database's parent directory when it does not exist.
///
/// # Errors
///
/// Returns an error if the database directory cannot be created, connection
/// options cannot be parsed, the pool cannot be created, or a pending migration
/// fails.
pub async fn init(database_url: &str) -> Result<SqlitePool> {
    create_parent_directory(database_url)?;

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

/// Creates the parent directory for a file-backed SQLite database.
fn create_parent_directory(database_url: &str) -> Result<()> {
    let Some(path) = database_url.strip_prefix("sqlite://") else {
        return Ok(());
    };

    // SQLite connection options may also be supplied as URL query parameters.
    let path = path.split('?').next().unwrap_or(path);
    let database_path = Path::new(path);

    if let Some(parent) = database_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }

    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn init_creates_missing_database_parent_directory() {
        let temp_dir = tempfile::tempdir_in(".").unwrap();
        let database_directory = temp_dir.path().join("nested");
        let database_path = database_directory.join("ap-mapper.db");
        let database_url = format!("sqlite://{}", database_path.display());

        let pool = init(&database_url).await.unwrap();

        assert!(database_directory.is_dir());
        assert!(database_path.is_file());

        pool.close().await;
    }
}
