//! Shared application state injected into API handlers.

use std::path::{Path, PathBuf};

use sqlx::SqlitePool;

use crate::scan::Scanner;

/// Default directory used to store uploaded floor-plan images.
pub const DEFAULT_FLOOR_PLAN_DIR: &str = "/data/floorplans";

/// State shared by all requests handled by the application router.
#[derive(Clone)]
pub struct AppState {
    /// Connection pool for the application's SQLite database.
    pub db: SqlitePool,
    /// Filesystem directory containing uploaded floor-plan images.
    pub floor_plan_dir: PathBuf,
    /// Shared scanner used by live scan subscriptions.
    pub scanner: Scanner,
}

impl AppState {
    /// Creates application state using the default floor-plan storage directory.
    pub fn new(db: SqlitePool) -> Self {
        Self::with_floor_plan_dir(db, DEFAULT_FLOOR_PLAN_DIR)
    }

    /// Creates application state with an explicit floor-plan storage directory.
    ///
    /// This is useful for isolating filesystem state in integration tests.
    pub fn with_floor_plan_dir(db: SqlitePool, floor_plan_dir: impl AsRef<Path>) -> Self {
        Self {
            db,
            floor_plan_dir: floor_plan_dir.as_ref().to_path_buf(),
            scanner: Scanner::new(),
        }
    }
}
