//! Application construction and composition.

use anyhow::Result;
use axum::Router;
use tower_http::{
    services::ServeDir,
    trace::{DefaultOnFailure, DefaultOnResponse, TraceLayer},
};
use tracing::Level;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    api::{self, state::AppState},
    db,
    frontend,
};

const DATABASE_URL: &str = "sqlite://data/ap-mapper.db";

/// Initializes the database and builds the application router.
///
/// The returned router is ready to be served, but does not bind a network
/// listener. The executable owns listener configuration and server lifecycle.
///
/// # Errors
///
/// Returns an error if database initialization or migration fails.
pub async fn build_router() -> Result<Router> {
    let db = db::init(DATABASE_URL).await?;
    tracing::info!("Database initialized");

    Ok(router_with_state(AppState::new(db)))
}

/// Builds the complete application router from an existing application state.
///
/// This is also used by integration tests to supply an isolated database and
/// floor-plan directory without initializing production resources.
pub fn router_with_state(state: AppState) -> Router {
    let floor_plan_dir = state.floor_plan_dir.clone();
    let (api_router, openapi) = api::router().with_state(state).split_for_parts();

    api_router
        .nest_service("/floorplans", ServeDir::new(floor_plan_dir))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", openapi))
        .fallback_service(frontend::router())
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
        )
}
