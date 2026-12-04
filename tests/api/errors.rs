//! Integration tests for public API error descriptions.

mod common;

use axum::http::{Method, StatusCode};
use serde_json::Value;

use common::{request, response_json, setup};

#[tokio::test]
async fn get_error_description_returns_known_error_metadata() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/errors/floor-not-found", None).await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["type"], "/errors/floor-not-found");
    assert_eq!(body["title"], "Floor Not Found");
    assert_eq!(body["status"], 404);
    assert_eq!(body["code"], "FLOOR_NOT_FOUND");
    assert_eq!(body["description"], "The specified floor does not exist");
}

#[tokio::test]
async fn get_error_description_returns_not_found_for_unknown_code() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/errors/not-a-known-error", None).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body: Value = response_json(response).await;

    assert_eq!(body["type"], "/errors/not-a-known-error");
    assert_eq!(body["title"], "Error Not Found");
    assert_eq!(body["status"], 404);
    assert_eq!(body["code"], "ERROR_NOT_FOUND");
}

#[tokio::test]
async fn api_error_type_uses_its_public_description_path() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/api/aps/missing-ap", None).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body: Value = response_json(response).await;

    assert_eq!(body["type"], "/errors/access-point-not-found");
}
