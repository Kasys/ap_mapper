//! Integration tests for the hosted frontend.

use axum::{
    http::{Method, StatusCode},
};

use crate::common::{request, response_bytes, setup};

#[tokio::test]
async fn serves_frontend_index_at_root() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/", None).await;

    assert_eq!(response.status(), StatusCode::OK);

    let body = response_bytes(response).await;
    let html = String::from_utf8(body.to_vec()).expect("Frontend HTML should be UTF-8");

    assert!(html.contains("<title>AP Mapper"));
}

#[tokio::test]
async fn serves_frontend_stylesheet() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/styles/reset.css", None).await;

    assert_eq!(response.status(), StatusCode::OK);

    let body = response_bytes(response).await;
    let css = String::from_utf8(body.to_vec()).expect("Frontend CSS should be UTF-8");

    assert!(css.contains("box-sizing: border-box"));
}
