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

pub struct TestApp {
    pub router: Router,
    pub db: SqlitePool,
}

/// Creates a fresh application with an in-memory database.
pub async fn setup() -> TestApp {
    let db = db::init_in_memory()
        .await
        .expect("Failed to initialize test database");

    let app_state = AppState::new(db.clone());

    let (router, _) = api::router().with_state(app_state).split_for_parts();

    TestApp { router, db }
}

/// Sends an HTTP request to the application.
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

/// Deserializes an HTTP response body into JSON.
pub async fn response_json<T: DeserializeOwned>(response: Response) -> T {
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("Failed to read response body");

    serde_json::from_slice(&body).expect("Failed to deserialize response body")
}
