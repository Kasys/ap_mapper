//! Prepares a disposable SQLite database for SQLx compile-time query checking.

use std::{
    fs,
    path::Path,
};

use sqlx::{
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

fn main() {
    println!("cargo:rerun-if-changed=migrations");

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("failed to create build-script Tokio runtime");

    runtime.block_on(prepare_compile_time_database());

    // SQLx query macros read DATABASE_URL while the crate is compiled.
    // Keep this database separate from the runtime database configured in .env.
    println!("cargo:rustc-env=DATABASE_URL=sqlite://target/sqlx-build.db");
}

async fn prepare_compile_time_database() {
    let database_path = Path::new("target/sqlx-build.db");
    fs::create_dir_all(database_path.parent().expect("database path has a parent"))
        .expect("failed to create compile-time database directory");

    // Rebuild from migrations so deleted or changed migrations cannot leave a
    // stale schema behind.
    if database_path.exists() {
        fs::remove_file(database_path).expect("failed to remove old compile-time database");
    }

    let options = SqliteConnectOptions::new()
        .filename(database_path)
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("failed to create compile-time SQLite database");

    let migrator = Migrator::new(Path::new("migrations"))
        .await
        .expect("failed to load database migrations");

    migrator
        .run(&pool)
        .await
        .expect("failed to apply migrations to compile-time database");

    pool.close().await;
}
