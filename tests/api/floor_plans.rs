//! Integration tests for floor-plan image endpoints and static serving.

use axum::http::{Method, StatusCode};
use std::fs;
use uuid::Uuid;

use crate::common::{
    db_helper::create_test_floor, binary_request, request, response_bytes, setup,
};

const IMAGE: &[u8] = b"not actually decoded; content type is authoritative";

#[tokio::test]
async fn upload_floor_plan_stores_image_and_returns_public_url() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;

    let response = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", IMAGE.to_vec()).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    let filename = url.strip_prefix("/floorplans/").unwrap();
    let (id, extension) = filename.split_once('.').unwrap();
    Uuid::parse_str(id).unwrap();
    assert_eq!(extension, "png");
    assert_eq!(fs::read(app.floor_plan_dir.path().join(filename)).unwrap(), IMAGE);
}

#[tokio::test]
async fn upload_floor_plan_replaces_previous_file() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;

    let first = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/jpeg", b"first".to_vec()).await;
    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    let old_url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    let old_filename = old_url.strip_prefix("/floorplans/").unwrap().to_string();

    let second = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", b"second".to_vec()).await;
    assert_eq!(second.status(), StatusCode::NO_CONTENT);

    let new_url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    let new_filename = new_url.strip_prefix("/floorplans/").unwrap();
    assert_ne!(old_filename, new_filename);
    assert!(!app.floor_plan_dir.path().join(old_filename).exists());
    assert_eq!(fs::read(app.floor_plan_dir.path().join(new_filename)).unwrap(), b"second");
}

#[tokio::test]
async fn upload_floor_plan_rejects_non_image_media_type_without_changes() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;

    let response = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "application/pdf", b"document".to_vec()).await;

    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    let url: Option<String> = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    assert_eq!(url, None);
    assert_eq!(fs::read_dir(app.floor_plan_dir.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn upload_floor_plan_rejects_body_larger_than_100_mib() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;

    let response = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", vec![0; 100 * 1024 * 1024 + 1]).await;

    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    let url: Option<String> = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    assert_eq!(url, None);
    assert_eq!(fs::read_dir(app.floor_plan_dir.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn upload_floor_plan_returns_not_found_for_missing_floor() {
    let app = setup().await;
    let response = binary_request(&app, Method::PUT, "/api/floors/missing/plan", "image/png", IMAGE.to_vec()).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn get_floor_plan_returns_image_bytes_and_content_type() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;
    let upload = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", IMAGE.to_vec()).await;
    assert_eq!(upload.status(), StatusCode::NO_CONTENT);

    let response = request(&app, Method::GET, "/api/floors/floor-1/plan", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers().get("content-type").unwrap(), "image/png");
    assert_eq!(response_bytes(response).await.as_ref(), IMAGE);
}

#[tokio::test]
async fn get_floor_plan_returns_not_found_for_missing_floor_or_plan_file() {
    let app = setup().await;
    let missing_floor = request(&app, Method::GET, "/api/floors/missing/plan", None).await;
    assert_eq!(missing_floor.status(), StatusCode::NOT_FOUND);

    create_test_floor(&app, "floor-1").await;
    let no_plan = request(&app, Method::GET, "/api/floors/floor-1/plan", None).await;
    assert_eq!(no_plan.status(), StatusCode::NOT_FOUND);

    sqlx::query!(
        "UPDATE floors SET floor_plan_url = ? WHERE id = ?",
        "/floorplans/00000000-0000-0000-0000-000000000001.png",
        "floor-1"
    ).execute(&app.db).await.unwrap();
    let missing_file = request(&app, Method::GET, "/api/floors/floor-1/plan", None).await;
    assert_eq!(missing_file.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn static_floor_plan_url_serves_uploaded_image() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;
    let upload = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/jpeg", IMAGE.to_vec()).await;
    assert_eq!(upload.status(), StatusCode::NO_CONTENT);
    let url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();

    let response = request(&app, Method::GET, &url, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers().get("content-type").unwrap(), "image/jpeg");
    assert_eq!(response_bytes(response).await.as_ref(), IMAGE);
}

#[tokio::test]
async fn delete_floor_plan_clears_reference_and_removes_file() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;
    let upload = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", IMAGE.to_vec()).await;
    assert_eq!(upload.status(), StatusCode::NO_CONTENT);
    let url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    let filename = url.strip_prefix("/floorplans/").unwrap();

    let response = request(&app, Method::DELETE, "/api/floors/floor-1/plan", None).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let url: Option<String> = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    assert_eq!(url, None);
    assert!(!app.floor_plan_dir.path().join(filename).exists());
}

#[tokio::test]
async fn delete_floor_plan_returns_not_found_when_no_plan_is_associated() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;
    let response = request(&app, Method::DELETE, "/api/floors/floor-1/plan", None).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_floor_plan_clears_reference_when_file_is_already_missing() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;
    sqlx::query!(
        "UPDATE floors SET floor_plan_url = ? WHERE id = ?",
        "/floorplans/00000000-0000-0000-0000-000000000001.png",
        "floor-1"
    ).execute(&app.db).await.unwrap();

    let response = request(&app, Method::DELETE, "/api/floors/floor-1/plan", None).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let url: Option<String> = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    assert_eq!(url, None);
}

#[tokio::test]
async fn delete_floor_removes_associated_floor_plan_file() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;
    let upload = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", IMAGE.to_vec()).await;
    assert_eq!(upload.status(), StatusCode::NO_CONTENT);
    let url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    let filename = url.strip_prefix("/floorplans/").unwrap();

    let response = request(&app, Method::DELETE, "/api/floors/floor-1", None).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(!app.floor_plan_dir.path().join(filename).exists());
}

#[tokio::test]
async fn delete_floor_succeeds_when_associated_floor_plan_file_is_missing() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;
    sqlx::query!(
        "UPDATE floors SET floor_plan_url = ? WHERE id = ?",
        "/floorplans/00000000-0000-0000-0000-000000000001.png",
        "floor-1"
    ).execute(&app.db).await.unwrap();

    let response = request(&app, Method::DELETE, "/api/floors/floor-1", None).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}


#[tokio::test]
async fn delete_floor_plan_returns_not_found_for_missing_floor() {
    let app = setup().await;
    let response = request(&app, Method::DELETE, "/api/floors/missing/plan", None).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn upload_floor_plan_restores_previous_file_when_database_update_fails() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;

    let first = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", b"original".to_vec()).await;
    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    let old_url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    let old_filename = old_url.strip_prefix("/floorplans/").unwrap();

    sqlx::query(
        "CREATE TRIGGER reject_floor_plan_url_update
         BEFORE UPDATE OF floor_plan_url ON floors
         BEGIN SELECT RAISE(ABORT, 'simulated database failure'); END",
    ).execute(&app.db).await.unwrap();

    let replacement = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/jpeg", b"replacement".to_vec()).await;
    assert_eq!(replacement.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let current_url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    assert_eq!(current_url, old_url);
    assert_eq!(fs::read(app.floor_plan_dir.path().join(old_filename)).unwrap(), b"original");
    assert_eq!(fs::read_dir(app.floor_plan_dir.path()).unwrap().count(), 1);
}

#[tokio::test]
async fn delete_floor_plan_restores_file_when_database_update_fails() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;

    let upload = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", b"original".to_vec()).await;
    assert_eq!(upload.status(), StatusCode::NO_CONTENT);
    let url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    let filename = url.strip_prefix("/floorplans/").unwrap();

    sqlx::query(
        "CREATE TRIGGER reject_floor_plan_clear
         BEFORE UPDATE OF floor_plan_url ON floors
         WHEN NEW.floor_plan_url IS NULL
         BEGIN SELECT RAISE(ABORT, 'simulated database failure'); END",
    ).execute(&app.db).await.unwrap();

    let response = request(&app, Method::DELETE, "/api/floors/floor-1/plan", None).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let current_url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    assert_eq!(current_url, url);
    assert_eq!(fs::read(app.floor_plan_dir.path().join(filename)).unwrap(), b"original");
}

#[tokio::test]
async fn delete_floor_restores_floor_plan_file_when_database_delete_fails() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;

    let upload = binary_request(&app, Method::PUT, "/api/floors/floor-1/plan", "image/png", b"original".to_vec()).await;
    assert_eq!(upload.status(), StatusCode::NO_CONTENT);
    let url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    let filename = url.strip_prefix("/floorplans/").unwrap();

    sqlx::query(
        "CREATE TRIGGER reject_floor_delete
         BEFORE DELETE ON floors
         BEGIN SELECT RAISE(ABORT, 'simulated database failure'); END",
    ).execute(&app.db).await.unwrap();

    let response = request(&app, Method::DELETE, "/api/floors/floor-1", None).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let current_url: String = sqlx::query_scalar("SELECT floor_plan_url FROM floors WHERE id = 'floor-1'")
        .fetch_one(&app.db).await.unwrap();
    assert_eq!(current_url, url);
    assert_eq!(fs::read(app.floor_plan_dir.path().join(filename)).unwrap(), b"original");
}


#[tokio::test]
async fn upload_and_retrieve_unknown_image_media_type() {
    let app = setup().await;
    create_test_floor(&app, "floor-1").await;

    let upload = binary_request(
        &app,
        Method::PUT,
        "/api/floors/floor-1/plan",
        "image/x-custom",
        b"custom image".to_vec(),
    )
    .await;
    assert_eq!(upload.status(), StatusCode::NO_CONTENT);

    let response = request(&app, Method::GET, "/api/floors/floor-1/plan", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers().get("content-type").unwrap(), "image/x-custom");
    assert_eq!(response_bytes(response).await.as_ref(), b"custom image");
}
