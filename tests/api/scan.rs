//! Integration tests for the live scanning endpoint.

use axum::{http::{Method, StatusCode, header::CONTENT_TYPE}};

use crate::common::{request, setup};

#[tokio::test]
async fn scan_endpoint_opens_an_sse_stream() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/api/scan", None).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(CONTENT_TYPE).unwrap(),
        "text/event-stream"
    );
}
