//! Shared setup and HTTP helpers for API integration tests.

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request},
    response::Response,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use sqlx::SqlitePool;
use tower::ServiceExt;

use ap_mapper::{api, api::state::AppState, db};

pub mod db_helper;

/// Test application containing the real router and its isolated database.
pub struct TestApp {
    /// Router configured with the test application's state.
    pub router: Router,
    /// In-memory database used by the router and test assertions.
    pub db: SqlitePool,
}

/// Builds the application with a fresh migrated in-memory database.
///
/// # Panics
///
/// Panics if the test database cannot be initialized.
pub async fn setup() -> TestApp {
    let db = db::init_in_memory()
        .await
        .expect("Failed to initialize test database");

    let app_state = AppState::new(db.clone());

    let (router, _) = api::router().with_state(app_state).split_for_parts();

    TestApp { router, db }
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
