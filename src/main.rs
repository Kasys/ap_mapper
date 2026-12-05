//! Starts the AP Mapper HTTP server and exposes its OpenAPI document.

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::Result;
use tower_http::{
    services::ServeDir,
    trace::{DefaultOnFailure, DefaultOnResponse, TraceLayer},
};
use tracing::Level;
use tracing_appender::{non_blocking::WorkerGuard, rolling};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};
use utoipa_swagger_ui::SwaggerUi;

pub use ap_mapper::{api, db};

const LOG_DIRECTORY: &str = "logs";
const LOG_FILE_PREFIX: &str = "ap-mapper";
const MAX_LOG_FILES: usize = 7;
const LOG_CLEANUP_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// Initializes console and daily rolling-file logging.
fn init_logging() -> Result<WorkerGuard> {
    fs::create_dir_all(LOG_DIRECTORY)?;

    let file_appender = rolling::daily(LOG_DIRECTORY, LOG_FILE_PREFIX);
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);

    let span_events = if std::env::var("TRACE_SPANS").is_ok() {
        tracing_subscriber::fmt::format::FmtSpan::ENTER
            | tracing_subscriber::fmt::format::FmtSpan::CLOSE
    } else {
        tracing_subscriber::fmt::format::FmtSpan::NONE
    };

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stdout)
                .with_span_events(span_events.clone()),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(file_writer)
                .with_span_events(span_events),
        )
        .init();

    Ok(guard)
}

/// Removes the oldest daily log files once the retention limit is exceeded.
fn prune_old_logs() -> Result<()> {
    prune_old_logs_in(Path::new(LOG_DIRECTORY), MAX_LOG_FILES)
}

fn prune_old_logs_in(directory: &Path, max_files: usize) -> Result<()> {
    let prefix = format!("{LOG_FILE_PREFIX}.");
    let mut log_files = fs::read_dir(directory)?
        .filter_map(std::result::Result::ok)
        .filter_map(|entry| {
            let file_type = entry.file_type().ok()?;
            let file_name = entry.file_name();
            (file_type.is_file() && file_name.to_string_lossy().starts_with(prefix.as_str()))
                .then_some(entry.path())
        })
        .collect::<Vec<PathBuf>>();

    log_files.sort();

    let excess = log_files.len().saturating_sub(max_files);
    for path in log_files.into_iter().take(excess) {
        fs::remove_file(path)?;
    }

    Ok(())
}

/// Initializes logging, the database, and the application router before serving HTTP requests.
///
/// # Errors
///
/// Returns an error if logging setup, database initialization, listener binding, or HTTP serving fails.
#[tokio::main]
async fn main() -> Result<()> {
    // Keep the guard alive for the lifetime of the application so buffered file logs are flushed.
    let _logging_guard = init_logging()?;
    tracing::info!("Logging initialized");

    if let Err(error) = prune_old_logs() {
        tracing::warn!(%error, "Failed to prune old log files");
    }

    tokio::spawn(async {
        let mut interval = tokio::time::interval(LOG_CLEANUP_INTERVAL);

        loop {
            interval.tick().await;
            if let Err(error) = prune_old_logs() {
                tracing::warn!(%error, "Failed to prune old log files");
            }
        }
    });

    let db = db::init("sqlite://data/ap-mapper.db").await?;
    tracing::info!("Database initialized");

    let app_state = api::state::AppState::new(db);

    let (router, openapi) = api::app_router(app_state);
    let app = router
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", openapi))
        .fallback_service(ServeDir::new("frontend").append_index_html_on_directories(true))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &axum::http::Request<_>| {
                    tracing::info_span!(
                        "http_request",
                        method = %request.method(),
                        path = request.uri().path(),
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO))
                .on_failure(DefaultOnFailure::new().level(Level::WARN)),
        );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    tracing::info!(address = %listener.local_addr()?, "HTTP server listening");

    axum::serve(listener, app).await?;
    tracing::info!("HTTP server stopped");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prune_old_logs_keeps_seven_newest_daily_files() -> Result<()> {
        let directory = tempfile::tempdir()?;

        for day in 1..=9 {
            let file_name = format!("{LOG_FILE_PREFIX}.2026-12-{day:02}");
            fs::write(directory.path().join(file_name), b"log")?;
        }
        fs::write(directory.path().join("unrelated.log"), b"log")?;

        prune_old_logs_in(directory.path(), MAX_LOG_FILES)?;

        let mut retained_files = fs::read_dir(directory.path())?
            .filter_map(std::result::Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|file_name| file_name.starts_with("ap-mapper."))
            .collect::<Vec<_>>();
        retained_files.sort();

        assert_eq!(retained_files.len(), MAX_LOG_FILES);
        assert_eq!(
            retained_files.first().map(String::as_str),
            Some("ap-mapper.2026-12-03")
        );
        assert_eq!(
            retained_files.last().map(String::as_str),
            Some("ap-mapper.2026-12-09")
        );
        assert!(directory.path().join("unrelated.log").exists());

        Ok(())
    }
}
