//! Integration tests for floor endpoints.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::common::{
    db_helper::{count_access_points, count_bssids, insert_test_access_point},
    request, response_json, setup,
};

#[tokio::test]
async fn create_floor_returns_complete_floor() {
    let app = setup().await;

    let response = request(
        &app,
        Method::POST,
        "/api/floors",
        Some(json!({
            "name": "First Floor",
            "description": "Main level",
            "level": 1
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = response_json(response).await;
    assert_eq!(body["name"], "First Floor");
    assert_eq!(body["description"], "Main level");
    assert_eq!(body["level"], 1);
    assert_eq!(body["floor_plan_url"], Value::Null);
    assert_eq!(body["access_points"], json!([]));
    assert!(body["id"].as_str().is_some_and(|id| !id.is_empty()));

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM floors")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(count, 1);
}

#[tokio::test]
async fn create_floor_without_description() {
    let app = setup().await;

    let response = request(
        &app,
        Method::POST,
        "/api/floors",
        Some(json!({"name": "Ground Floor", "level": 0})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = response_json(response).await;
    assert_eq!(body["description"], Value::Null);
}

#[tokio::test]
async fn list_floors_empty() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/api/floors", None).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response_json(response).await;
    assert_eq!(body["floors"], json!([]));
}

#[tokio::test]
async fn list_floors_orders_by_name_then_level_and_allows_duplicate_names() {
    let app = setup().await;

    for (id, name, level) in [
        ("floor-z", "West", 0),
        ("floor-b", "East", 2),
        ("floor-a", "East", 1),
        ("floor-c", "East", 1),
    ] {
        sqlx::query!(
            "INSERT INTO floors (id, name, level) VALUES (?, ?, ?)",
            id,
            name,
            level
        )
        .execute(&app.db)
        .await
        .unwrap();
    }

    let response = request(&app, Method::GET, "/api/floors", None).await;
    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;
    let ids: Vec<&str> = body["floors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|floor| floor["id"].as_str().unwrap())
        .collect();

    assert_eq!(ids, vec!["floor-a", "floor-c", "floor-b", "floor-z"]);
}

#[tokio::test]
async fn list_floors_includes_access_point_counts() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, level) VALUES (?, ?, ?)",
        "floor-1",
        "Floor",
        1
    )
    .execute(&app.db)
    .await
    .unwrap();
    insert_test_access_point(&app, "ap-1", Some("floor-1"), None).await;
    insert_test_access_point(&app, "ap-2", Some("floor-1"), None).await;

    let response = request(&app, Method::GET, "/api/floors", None).await;
    let body: Value = response_json(response).await;

    assert_eq!(body["floors"][0]["ap_count"], 2);
}

#[tokio::test]
async fn get_floor_includes_access_points_and_positions() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, description, level) VALUES (?, ?, ?, ?)",
        "floor-1",
        "Floor",
        "Description",
        1
    )
    .execute(&app.db)
    .await
    .unwrap();
    insert_test_access_point(&app, "ap-1", Some("floor-1"), Some((12.5, 42.0))).await;

    let response = request(&app, Method::GET, "/api/floors/floor-1", None).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response_json(response).await;
    assert_eq!(body["id"], "floor-1");
    assert_eq!(body["access_points"].as_array().unwrap().len(), 1);
    assert_eq!(body["access_points"][0]["id"], "ap-1");
    assert_eq!(body["access_points"][0]["position"]["x"], 12.5);
    assert_eq!(body["access_points"][0]["position"]["y"], 42.0);
}

#[tokio::test]
async fn get_floor_not_found() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/api/floors/missing", None).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn update_floor_changes_supplied_fields_and_clears_description() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, description, level) VALUES (?, ?, ?, ?)",
        "floor-1",
        "Old name",
        "Old description",
        1
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::PATCH,
        "/api/floors/floor-1",
        Some(json!({"name": "New name", "description": null, "level": 3})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response_json(response).await;
    assert_eq!(body["name"], "New name");
    assert_eq!(body["description"], Value::Null);
    assert_eq!(body["level"], 3);
}

#[tokio::test]
async fn update_floor_can_set_description() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, level) VALUES (?, ?, ?)",
        "floor-1",
        "Original",
        0
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::PATCH,
        "/api/floors/floor-1",
        Some(json!({"description": "New description"})),
    )
    .await;

    let body: Value = response_json(response).await;
    assert_eq!(body["description"], "New description");
}

#[tokio::test]
async fn update_floor_preserves_omitted_fields() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, description, level) VALUES (?, ?, ?, ?)",
        "floor-1",
        "Original",
        "Keep me",
        4
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::PATCH,
        "/api/floors/floor-1",
        Some(json!({"name": "Changed"})),
    )
    .await;

    let body: Value = response_json(response).await;
    assert_eq!(body["name"], "Changed");
    assert_eq!(body["description"], "Keep me");
    assert_eq!(body["level"], 4);
}

#[tokio::test]
async fn update_floor_not_found() {
    let app = setup().await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/floors/missing",
        Some(json!({"name": "Changed"})),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_floor_unlinks_access_points_and_removes_floor_plan_reference() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, level, floor_plan_url) VALUES (?, ?, ?, ?)",
        "floor-1",
        "Floor",
        1,
        "floor-plans/floor-1.png"
    )
    .execute(&app.db)
    .await
    .unwrap();
    insert_test_access_point(&app, "ap-1", Some("floor-1"), None).await;
    sqlx::query!(
        "INSERT INTO bssids (mac, ssid, band, frequency, access_point_id) VALUES (?, ?, ?, ?, ?)",
        "AA:BB:CC:DD:EE:03",
        "Network",
        "5GHz",
        5180_i64,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(&app, Method::DELETE, "/api/floors/floor-1", None).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_access_points(&app).await, 1);
    let floor_id: Option<String> =
        sqlx::query_scalar("SELECT floor_id FROM access_points WHERE id = 'ap-1'")
            .fetch_one(&app.db)
            .await
            .unwrap();
    assert_eq!(floor_id, None);
    let floor_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM floors")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(floor_count, 0);
    assert_eq!(count_bssids(&app).await, 1);
    let bssid_assignment: Option<String> =
        sqlx::query_scalar("SELECT access_point_id FROM bssids")
            .fetch_one(&app.db)
            .await
            .unwrap();
    assert_eq!(bssid_assignment.as_deref(), Some("ap-1"));
}

#[tokio::test]
async fn delete_floor_deletes_access_points_and_unlinks_bssids_by_default() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, level) VALUES (?, ?, ?)",
        "floor-1",
        "Floor",
        1
    )
    .execute(&app.db)
    .await
    .unwrap();
    insert_test_access_point(&app, "ap-1", Some("floor-1"), None).await;
    sqlx::query!(
        "INSERT INTO bssids (mac, ssid, band, frequency, access_point_id) VALUES (?, ?, ?, ?, ?)",
        "AA:BB:CC:DD:EE:01",
        "Network",
        "5GHz",
        5180_i64,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::DELETE,
        "/api/floors/floor-1?delete_access_points=true",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_access_points(&app).await, 0);
    assert_eq!(count_bssids(&app).await, 1);
    let assignment: Option<String> =
        sqlx::query_scalar("SELECT access_point_id FROM bssids")
            .fetch_one(&app.db)
            .await
            .unwrap();
    assert_eq!(assignment, None);
}

#[tokio::test]
async fn delete_floor_deletes_access_points_and_their_bssids_when_requested() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, level) VALUES (?, ?, ?)",
        "floor-1",
        "Floor",
        1
    )
    .execute(&app.db)
    .await
    .unwrap();
    insert_test_access_point(&app, "ap-1", Some("floor-1"), None).await;
    sqlx::query!(
        "INSERT INTO bssids (mac, ssid, band, frequency, access_point_id) VALUES (?, ?, ?, ?, ?)",
        "AA:BB:CC:DD:EE:02",
        "Network",
        "5GHz",
        5180_i64,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::DELETE,
        "/api/floors/floor-1?delete_access_points=true&delete_bssids=true",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_access_points(&app).await, 0);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn delete_floor_rejects_deleting_bssids_without_access_points() {
    let app = setup().await;
    sqlx::query!(
        "INSERT INTO floors (id, name, level) VALUES (?, ?, ?)",
        "floor-1",
        "Floor",
        1
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::DELETE,
        "/api/floors/floor-1?delete_bssids=true",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let floor_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM floors")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(floor_count, 1);
}

#[tokio::test]
async fn delete_floor_not_found() {
    let app = setup().await;

    let response = request(&app, Method::DELETE, "/api/floors/missing", None).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
