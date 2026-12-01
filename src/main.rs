//! Starts the AP Mapper HTTP server and exposes its OpenAPI document.

use utoipa_swagger_ui::SwaggerUi;

use crate::api::state::AppState;

use anyhow::Result;

pub use ap_mapper::{api, db};

/// Initializes the database, builds the application router, and serves HTTP requests.
///
/// # Errors
///
/// Returns an error if production database initialization fails.
///
/// # Panics
///
/// Panics if binding the listener or serving the application fails.
#[tokio::main]
async fn main() -> Result<()> {
    let db = db::init("sqlite://data/ap-mapper.db").await?;

    let app_state = AppState::new(db);

    let (router, openapi) = api::router().with_state(app_state).split_for_parts();

    let app = router.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", openapi));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Listening on http://127.0.0.1:3000");

    axum::serve(listener, app).await.unwrap();

    Ok(())
}
