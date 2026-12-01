//! Shared application state injected into API handlers.

use sqlx::SqlitePool;

/// State shared by all requests handled by the application router.
#[derive(Clone)]
pub struct AppState {
    /// Connection pool for the application's SQLite database.
    pub db: SqlitePool,
}

impl AppState {
    /// Creates application state backed by the supplied connection pool.
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }
}
