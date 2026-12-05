//! Static frontend website routing.

use axum::Router;
use tower_http::services::ServeDir;

/// Builds the router that serves the frontend website.
///
/// The directory is relative to the process working directory. The root path
/// serves `index.html`, and nested directories may also resolve to their
/// respective index files.
pub fn router() -> Router {
    Router::new().fallback_service(
        ServeDir::new("frontend").append_index_html_on_directories(true),
    )
}
