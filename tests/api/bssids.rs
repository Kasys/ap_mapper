//! Integration tests for BSSID assignment, retrieval, and deletion endpoints.

use axum::http::{Method, StatusCode};
use serde_json::Value;

use crate::common::{
    db_helper::{count_bssids, insert_test_access_point, test_bssid},
    request, response_json, setup,
};

async fn insert_bssid(app: &crate::common::TestApp, mac: &str, access_point_id: Option<&str>) {
    sqlx::query!(
        "INSERT INTO bssids (mac, ssid, band, frequency, access_point_id) VALUES (?, ?, ?, ?, ?)",
        mac,
        "Stored Network",
        "2.4GHz",
        2412,
        access_point_id
    )
    .execute(&app.db)
    .await
    .unwrap();
}

#[tokio::test]
async fn assign_bssid_creates_and_assigns_new_bssid() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(&app, Method::PUT, "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01",
        Some(test_bssid("AA:BB:CC:DD:EE:01"))).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_bssids(&app).await, 1);
    let bssid = sqlx::query!(
        "SELECT ssid, band, frequency, access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    ).fetch_one(&app.db).await.unwrap();
    assert_eq!(bssid.ssid, "Test Network");
    assert_eq!(bssid.band, "5GHz");
    assert_eq!(bssid.frequency, 5180);
    assert_eq!(bssid.access_point_id.as_deref(), Some("ap-1"));
}

#[tokio::test]
async fn assign_bssid_claims_existing_unassigned_bssid() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "AA:BB:CC:DD:EE:01", None).await;

    let response = request(&app, Method::PUT, "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01",
        Some(test_bssid("AA:BB:CC:DD:EE:01"))).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let bssid = sqlx::query!(
        "SELECT ssid, access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    ).fetch_one(&app.db).await.unwrap();
    assert_eq!(bssid.ssid, "Test Network");
    assert_eq!(bssid.access_point_id.as_deref(), Some("ap-1"));
    assert_eq!(count_bssids(&app).await, 1);
}

#[tokio::test]
async fn assign_bssid_updates_existing_assignment_on_same_ap() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "AA:BB:CC:DD:EE:01", Some("ap-1")).await;

    let response = request(&app, Method::PUT, "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01",
        Some(test_bssid("AA:BB:CC:DD:EE:01"))).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let bssid = sqlx::query!(
        "SELECT ssid, access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    ).fetch_one(&app.db).await.unwrap();
    assert_eq!(bssid.ssid, "Test Network");
    assert_eq!(bssid.access_point_id.as_deref(), Some("ap-1"));
    assert_eq!(count_bssids(&app).await, 1);
}

#[tokio::test]
async fn assign_bssid_reassigns_from_another_ap() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_test_access_point(&app, "ap-2", None, None).await;
    insert_bssid(&app, "AA:BB:CC:DD:EE:01", Some("ap-1")).await;

    let response = request(&app, Method::PUT, "/api/aps/ap-2/bssids/AA:BB:CC:DD:EE:01",
        Some(test_bssid("AA:BB:CC:DD:EE:01"))).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let bssid = sqlx::query!(
        "SELECT ssid, access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    ).fetch_one(&app.db).await.unwrap();
    assert_eq!(bssid.ssid, "Test Network");
    assert_eq!(bssid.access_point_id.as_deref(), Some("ap-2"));
}

#[tokio::test]
async fn assign_bssid_rejects_nonexistent_access_point() {
    let app = setup().await;
    let response = request(&app, Method::PUT, "/api/aps/missing/bssids/AA:BB:CC:DD:EE:01",
        Some(test_bssid("AA:BB:CC:DD:EE:01"))).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn assign_bssid_rejects_invalid_mac() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    let response = request(&app, Method::PUT, "/api/aps/ap-1/bssids/not-a-mac",
        Some(test_bssid("not-a-mac"))).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn assign_bssid_rejects_mismatched_mac() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    let response = request(&app, Method::PUT, "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01",
        Some(test_bssid("AA:BB:CC:DD:EE:02"))).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn get_bssid_returns_assigned_bssid() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "AA:BB:CC:DD:EE:01", Some("ap-1")).await;

    let response = request(&app, Method::GET, "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01", None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response_json(response).await;
    assert_eq!(body["mac"], "AA:BB:CC:DD:EE:01");
    assert_eq!(body["ssid"], "Stored Network");
    assert_eq!(body["band"], "2.4GHz");
    assert_eq!(body["frequency"], 2412);
}

#[tokio::test]
async fn get_bssid_returns_not_found_for_missing_assignment() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    let response = request(&app, Method::GET, "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01", None).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn get_bssid_rejects_invalid_mac() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    let response = request(&app, Method::GET, "/api/aps/ap-1/bssids/not-a-mac", None).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn unassign_bssid_preserves_bssid_record() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "AA:BB:CC:DD:EE:01", Some("ap-1")).await;

    let response = request(&app, Method::DELETE, "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01", None).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_bssids(&app).await, 1);
    let bssid = sqlx::query!(
        "SELECT access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    ).fetch_one(&app.db).await.unwrap();
    assert!(bssid.access_point_id.is_none());
}


#[tokio::test]
async fn delete_bssid_removes_bssid_record_when_requested() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "AA:BB:CC:DD:EE:01", Some("ap-1")).await;

    let response = request(
        &app,
        Method::DELETE,
        "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01?delete_bssid=true",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_bssids(&app).await, 0);

    let bssid = sqlx::query!(
        "SELECT mac FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    )
    .fetch_optional(&app.db)
    .await
    .unwrap();

    assert!(bssid.is_none());
}

#[tokio::test]
async fn delete_bssid_preserves_record_when_delete_option_is_false() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "AA:BB:CC:DD:EE:01", Some("ap-1")).await;

    let response = request(
        &app,
        Method::DELETE,
        "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01?delete_bssid=false",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_bssids(&app).await, 1);

    let bssid = sqlx::query!(
        "SELECT access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert!(bssid.access_point_id.is_none());
}

#[tokio::test]
async fn unassign_bssid_returns_not_found_for_missing_assignment() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    let response = request(&app, Method::DELETE, "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01", None).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unassign_bssid_rejects_invalid_mac() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    let response = request(&app, Method::DELETE, "/api/aps/ap-1/bssids/not-a-mac", None).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}


#[tokio::test]
async fn assign_bssid_normalizes_lowercase_mac() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PUT,
        "/api/aps/ap-1/bssids/aa:bb:cc:dd:ee:01",
        Some(test_bssid("aa:bb:cc:dd:ee:01")),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let stored: String = sqlx::query_scalar("SELECT mac FROM bssids")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(stored, "AA:BB:CC:DD:EE:01");
}

#[tokio::test]
async fn get_bssid_matches_stored_mac_case_insensitively() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "aa:bb:cc:dd:ee:01", Some("ap-1")).await;

    let response = request(
        &app,
        Method::GET,
        "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response_json(response).await;
    assert_eq!(body["mac"], "aa:bb:cc:dd:ee:01");
}

#[tokio::test]
async fn unassign_bssid_matches_stored_mac_case_insensitively() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "aa:bb:cc:dd:ee:01", Some("ap-1")).await;

    let response = request(
        &app,
        Method::DELETE,
        "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_bssids(&app).await, 1);

    let access_point_id: Option<String> =
        sqlx::query_scalar("SELECT access_point_id FROM bssids WHERE mac = ?")
            .bind("aa:bb:cc:dd:ee:01")
            .fetch_one(&app.db)
            .await
            .unwrap();
    assert!(access_point_id.is_none());
}

#[tokio::test]
async fn delete_bssid_matches_stored_mac_case_insensitively() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_bssid(&app, "aa:bb:cc:dd:ee:01", Some("ap-1")).await;

    let response = request(
        &app,
        Method::DELETE,
        "/api/aps/ap-1/bssids/AA:BB:CC:DD:EE:01?delete_bssid=true",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn database_rejects_bssid_macs_that_only_differ_in_case() {
    let app = setup().await;
    insert_bssid(&app, "aa:bb:cc:dd:ee:01", None).await;

    let result = sqlx::query(
        "INSERT INTO bssids (mac, ssid, band, frequency) VALUES (?, ?, ?, ?)",
    )
    .bind("AA:BB:CC:DD:EE:01")
    .bind("Duplicate Network")
    .bind("5GHz")
    .bind(5180_i64)
    .execute(&app.db)
    .await;

    assert!(result.is_err());
    assert_eq!(count_bssids(&app).await, 1);
}

#[tokio::test]
async fn database_bssid_mac_equality_is_case_insensitive() {
    let app = setup().await;
    insert_bssid(&app, "aa:bb:cc:dd:ee:01", None).await;

    let found: Option<String> =
        sqlx::query_scalar("SELECT mac FROM bssids WHERE mac = ?")
            .bind("AA:BB:CC:DD:EE:01")
            .fetch_optional(&app.db)
            .await
            .unwrap();

    assert_eq!(found.as_deref(), Some("aa:bb:cc:dd:ee:01"));
}

