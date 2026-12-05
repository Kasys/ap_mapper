//! Shared setup and HTTP helpers for API integration tests.

use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{Method, Request},
    response::Response,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use sqlx::SqlitePool;
use tempfile::TempDir;
use tower::ServiceExt;

use ap_mapper::{api::state::AppState, app, db};

pub mod db_helper;

/// Test application containing the real router and its isolated database.
pub struct TestApp {
    /// Router configured with the test application's state.
    pub router: Router,
    /// In-memory database used by the router and test assertions.
    pub db: SqlitePool,
    /// Isolated directory used for floor-plan image files.
    pub floor_plan_dir: TempDir,
}

/// Builds the application with a fresh migrated in-memory database and isolated file storage.
///
/// # Panics
///
/// Panics if the test database or temporary directory cannot be initialized.
pub async fn setup() -> TestApp {
    let db = db::init_in_memory()
        .await
        .expect("Failed to initialize test database");
    let floor_plan_dir = tempfile::tempdir().expect("Failed to create floor-plan test directory");

    let app_state = AppState::with_floor_plan_dir(db.clone(), floor_plan_dir.path());
    let router = app::router_with_state(app_state);

    TestApp {
        router,
        db,
        floor_plan_dir,
    }
}

/// Sends an HTTP request through the application router without opening a network listener.
///
/// A JSON body is serialized and its content type is set when provided.
///
/// # Panics
///
/// Panics if the request cannot be built or the router returns a service error.
pub async fn request(app: &TestApp, method: Method, uri: &str, body: Option<Value>) -> Response {
    let mut builder = Request::builder().method(method).uri(uri);

    let body = match body {
        Some(json) => {
            builder = builder.header("content-type", "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };

    app.router
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap()
}

/// Sends a request with an arbitrary binary body and its supplied media type.
///
/// # Panics
///
/// Panics if the request cannot be built or the router returns a service error.
pub async fn binary_request(
    app: &TestApp,
    method: Method,
    uri: &str,
    content_type: &str,
    body: Vec<u8>,
) -> Response {
    app.router
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header("content-type", content_type)
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

/// Reads a response body and deserializes it as JSON.
///
/// # Panics
///
/// Panics if the body cannot be read or does not contain valid JSON for T.
pub async fn response_json<T: DeserializeOwned>(response: Response) -> T {
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("Failed to read response body");

    serde_json::from_slice(&body).expect("Failed to deserialize response body")
}

/// Reads a response body as bytes.
///
/// # Panics
///
/// Panics if the body cannot be read.
pub async fn response_bytes(response: Response) -> Bytes {
    to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("Failed to read response body")
}
