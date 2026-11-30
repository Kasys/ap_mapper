use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::Row;

use crate::common::{
    db_helper::{
        count_access_points, count_bssids, create_test_floor, insert_test_access_point, test_bssid,
    },
    request, response_json, setup,
};

/// Returns all access points.
#[tokio::test]
async fn list_access_points_empty() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(body["aps"], serde_json::json!([]));
}

/// Returns a single access point with its basic fields.
#[tokio::test]
async fn list_access_points_one() {
    let app = setup().await;

    sqlx::query!(
        "INSERT INTO access_points (id, name, description)
         VALUES (?, ?, ?)",
        "ap-1",
        "Access Point 1",
        "First access point"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(
        body["aps"],
        serde_json::json!([
            {
                "id": "ap-1",
                "name": "Access Point 1",
                "description": "First access point",
                "floor_id": null,
                "position": null,
                "bssid_count": 0
            }
        ])
    );
}

/// Returns all access points when multiple are registered.
#[tokio::test]
async fn list_access_points_multiple() {
    let app = setup().await;

    for (id, name) in [
        ("ap-1", "Access Point 1"),
        ("ap-2", "Access Point 2"),
        ("ap-3", "Access Point 3"),
    ] {
        sqlx::query!(
            "INSERT INTO access_points (id, name)
             VALUES (?, ?)",
            id,
            name
        )
        .execute(&app.db)
        .await
        .unwrap();
    }

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(body["aps"].as_array().unwrap().len(), 3);

    let mut ids: Vec<&str> = body["aps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|ap| ap["id"].as_str().unwrap())
        .collect();

    ids.sort_unstable();

    assert_eq!(ids, vec!["ap-1", "ap-2", "ap-3"]);
}

/// Returns the floor assignment when an access point has one.
#[tokio::test]
async fn list_access_points_with_floor() {
    let app = setup().await;

    sqlx::query!(
        "INSERT INTO floors (id, name, level)
         VALUES (?, ?, ?)",
        "floor-1",
        "First Floor",
        1
    )
    .execute(&app.db)
    .await
    .unwrap();

    sqlx::query!(
        "INSERT INTO access_points (id, name, floor_id)
         VALUES (?, ?, ?)",
        "ap-1",
        "Access Point 1",
        "floor-1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(body["aps"][0]["floor_id"], "floor-1");
}

/// Returns null when an access point has no floor assignment.
#[tokio::test]
async fn list_access_points_without_floor() {
    let app = setup().await;

    sqlx::query!(
        "INSERT INTO access_points (id, name)
         VALUES (?, ?)",
        "ap-1",
        "Access Point 1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(body["aps"][0]["floor_id"], Value::Null);
}

/// Returns null when an access point has no position.
#[tokio::test]
async fn list_access_points_without_position() {
    let app = setup().await;

    sqlx::query!(
        "INSERT INTO access_points (id, name)
         VALUES (?, ?)",
        "ap-1",
        "Access Point 1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(body["aps"][0]["position"], Value::Null);
}

/// Returns the correct coordinates of an access point.
#[tokio::test]
async fn list_access_points_with_position() {
    let app = setup().await;

    sqlx::query!(
        "INSERT INTO access_points (id, name, position_x, position_y)
         VALUES (?, ?, ?, ?)",
        "ap-1",
        "Access Point 1",
        12.5,
        24.75
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(
        body["aps"][0]["position"],
        serde_json::json!({
            "x": 12.5,
            "y": 24.75
        })
    );
}

/// Returns the correct number of associated BSSIDs.
#[tokio::test]
async fn list_access_points_with_bssids() {
    let app = setup().await;

    sqlx::query!(
        "INSERT INTO access_points (id, name)
         VALUES (?, ?)",
        "ap-1",
        "Access Point 1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    for (mac, ssid, band, frequency) in [
        ("AA:BB:CC:DD:EE:01", "Network 1", "2.4GHz", 2412),
        ("AA:BB:CC:DD:EE:02", "Network 2", "5GHz", 5180),
        ("AA:BB:CC:DD:EE:03", "Network 3", "6GHz", 5955),
    ] {
        sqlx::query!(
            "INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
             VALUES (?, ?, ?, ?, ?)",
            mac,
            ssid,
            band,
            frequency,
            "ap-1"
        )
        .execute(&app.db)
        .await
        .unwrap();
    }

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(body["aps"][0]["bssid_count"], 3);
}

/// Returns zero when an access point has no associated BSSIDs.
#[tokio::test]
async fn list_access_points_without_bssids() {
    let app = setup().await;

    sqlx::query!(
        "INSERT INTO access_points (id, name)
         VALUES (?, ?)",
        "ap-1",
        "Access Point 1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(&app, Method::GET, "/api/aps", None).await;

    assert_eq!(response.status(), 200);

    let body: Value = response_json(response).await;

    assert_eq!(body["aps"][0]["bssid_count"], 0);
}

#[tokio::test]
async fn create_access_point_name_only() {
    let app = crate::common::setup().await;

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = crate::common::response_json(response).await;

    assert_eq!(body["name"], "Test AP");
    assert!(body["id"].as_str().is_some());
    assert!(body["description"].is_null());
    assert!(body["floor_id"].is_null());
    assert!(body["position"].is_null());
    assert_eq!(body["bssids"], json!([]));

    assert_eq!(crate::common::db_helper::count_access_points(&app).await, 1);
    assert_eq!(crate::common::db_helper::count_bssids(&app).await, 0);
}

#[tokio::test]
async fn create_access_point_with_description() {
    let app = crate::common::setup().await;

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "description": "Access point in the main hall"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = crate::common::response_json(response).await;

    assert_eq!(body["name"], "Test AP");
    assert_eq!(body["description"], "Access point in the main hall");

    assert_eq!(crate::common::db_helper::count_access_points(&app).await, 1);
}

#[tokio::test]
async fn create_access_point_with_floor() {
    let app = crate::common::setup().await;

    crate::common::db_helper::create_test_floor(&app, "floor-1").await;

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "floor_id": "floor-1"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = crate::common::response_json(response).await;

    assert_eq!(body["floor_id"], "floor-1");

    let db_ap = sqlx::query!(
        "SELECT floor_id FROM access_points WHERE id = ?",
        body["id"].as_str().unwrap()
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert_eq!(db_ap.floor_id.as_deref(), Some("floor-1"));
}

#[tokio::test]
async fn create_access_point_with_position() {
    let app = crate::common::setup().await;

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "position": {
                "x": 125.5,
                "y": 250.75
            }
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = crate::common::response_json(response).await;

    assert_eq!(body["position"]["x"], 125.5);
    assert_eq!(body["position"]["y"], 250.75);

    let db_ap = sqlx::query!(
        "SELECT position_x, position_y FROM access_points WHERE id = ?",
        body["id"].as_str().unwrap()
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert_eq!(db_ap.position_x, Some(125.5));
    assert_eq!(db_ap.position_y, Some(250.75));
}

#[tokio::test]
async fn create_access_point_with_bssids() {
    let app = crate::common::setup().await;

    let bssid = crate::common::db_helper::test_bssid("AA:BB:CC:DD:EE:01");

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "bssids": [bssid]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = crate::common::response_json(response).await;

    assert_eq!(body["bssids"].as_array().unwrap().len(), 1);
    assert_eq!(body["bssids"][0]["mac"], "AA:BB:CC:DD:EE:01");
    assert_eq!(body["bssids"][0]["ssid"], "Test Network");
    assert_eq!(body["bssids"][0]["band"], "5GHz");
    assert_eq!(body["bssids"][0]["frequency"], 5180);

    assert_eq!(crate::common::db_helper::count_access_points(&app).await, 1);
    assert_eq!(crate::common::db_helper::count_bssids(&app).await, 1);

    let db_bssid = sqlx::query!(
        "SELECT access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert_eq!(db_bssid.access_point_id.as_deref(), body["id"].as_str());
}

#[tokio::test]
async fn create_access_point_with_all_optional_fields() {
    let app = crate::common::setup().await;

    crate::common::db_helper::create_test_floor(&app, "floor-1").await;

    let bssid1 = crate::common::db_helper::test_bssid("AA:BB:CC:DD:EE:01");
    let bssid2 = crate::common::db_helper::test_bssid("AA:BB:CC:DD:EE:02");

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "description": "Main hall access point",
            "floor_id": "floor-1",
            "position": {
                "x": 100.5,
                "y": 200.75
            },
            "bssids": [bssid1, bssid2]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = crate::common::response_json(response).await;

    assert!(body["id"].as_str().is_some());
    assert_eq!(body["name"], "Test AP");
    assert_eq!(body["description"], "Main hall access point");
    assert_eq!(body["floor_id"], "floor-1");
    assert_eq!(body["position"]["x"], 100.5);
    assert_eq!(body["position"]["y"], 200.75);

    assert_eq!(body["bssids"].as_array().unwrap().len(), 2);

    let macs: Vec<&str> = body["bssids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|bssid| bssid["mac"].as_str().unwrap())
        .collect();

    assert!(macs.contains(&"AA:BB:CC:DD:EE:01"));
    assert!(macs.contains(&"AA:BB:CC:DD:EE:02"));

    assert_eq!(crate::common::db_helper::count_access_points(&app).await, 1);
    assert_eq!(crate::common::db_helper::count_bssids(&app).await, 2);
}

#[tokio::test]
async fn create_access_point_with_nonexistent_floor() {
    let app = crate::common::setup().await;

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "floor_id": "nonexistent-floor",
            "bssids": [
                crate::common::db_helper::test_bssid("AA:BB:CC:DD:EE:01")
            ]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    assert_eq!(crate::common::db_helper::count_access_points(&app).await, 0);
    assert_eq!(crate::common::db_helper::count_bssids(&app).await, 0);
}

#[tokio::test]
async fn create_access_point_with_duplicate_bssid() {
    let app = crate::common::setup().await;

    // Create a BSSID that already exists in the database.
    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency)
        VALUES (?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:01",
        "Existing Network",
        "5GHz",
        5180
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "bssids": [
                crate::common::db_helper::test_bssid("AA:BB:CC:DD:EE:01")
            ]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);

    // The failed creation must not leave an access point behind.
    assert_eq!(crate::common::db_helper::count_access_points(&app).await, 0);

    // The pre-existing BSSID must remain untouched.
    assert_eq!(crate::common::db_helper::count_bssids(&app).await, 1);

    let db_bssid = sqlx::query!(
        "SELECT ssid, access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert_eq!(db_bssid.ssid, "Existing Network");
    assert!(db_bssid.access_point_id.is_none());
}

#[tokio::test]
async fn create_access_point_with_duplicate_bssid_in_request() {
    let app = crate::common::setup().await;

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "bssids": [
                crate::common::db_helper::test_bssid("AA:BB:CC:DD:EE:01"),
                crate::common::db_helper::test_bssid("AA:BB:CC:DD:EE:01")
            ]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);

    // Neither the access point nor either BSSID should be persisted.
    assert_eq!(crate::common::db_helper::count_access_points(&app).await, 0);
    assert_eq!(crate::common::db_helper::count_bssids(&app).await, 0);
}

#[tokio::test]
async fn create_access_point_without_name() {
    let app = crate::common::setup().await;

    let response = crate::common::request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "description": "Access point without a name"
        })),
    )
    .await;

    // Axum rejects requests that cannot be deserialized into the required
    // CreateAccessPointRequest.
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    assert_eq!(crate::common::db_helper::count_access_points(&app).await, 0);
    assert_eq!(crate::common::db_helper::count_bssids(&app).await, 0);
}

// Get existing access point.
#[tokio::test]
async fn get_access_point() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(&app, Method::GET, "/api/aps/ap-1", None).await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["id"], "ap-1");
    assert_eq!(body["name"], "Test Access Point");
    assert_eq!(body["description"], "Test Description");
    assert_eq!(body["floor_id"], Value::Null);
    assert_eq!(body["position"], Value::Null);
    assert_eq!(body["bssids"], json!([]));
}

// Get access point with associated BSSIDs.
#[tokio::test]
async fn get_access_point_with_bssids() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:01",
        "Network 1",
        "5GHz",
        5180,
        "ap-1",
    )
    .execute(&app.db)
    .await
    .expect("Failed to create test BSSID");

    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:02",
        "Network 2",
        "2.4GHz",
        2412,
        "ap-1",
    )
    .execute(&app.db)
    .await
    .expect("Failed to create test BSSID");

    let response = request(&app, Method::GET, "/api/aps/ap-1", None).await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["id"], "ap-1");
    assert_eq!(body["bssids"].as_array().unwrap().len(), 2);

    assert_eq!(
        body["bssids"],
        json!([
            {
                "mac": "AA:BB:CC:DD:EE:01",
                "ssid": "Network 1",
                "band": "5GHz",
                "frequency": 5180
            },
            {
                "mac": "AA:BB:CC:DD:EE:02",
                "ssid": "Network 2",
                "band": "2.4GHz",
                "frequency": 2412
            }
        ])
    );
}

// Get access point without associated BSSIDs.
#[tokio::test]
async fn get_access_point_without_bssids() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(&app, Method::GET, "/api/aps/ap-1", None).await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["id"], "ap-1");
    assert_eq!(body["bssids"], json!([]));
}

// Get access point with floor assignment and position.
#[tokio::test]
async fn get_access_point_with_floor_and_position() {
    let app = setup().await;

    create_test_floor(&app, "floor-1").await;

    insert_test_access_point(&app, "ap-1", Some("floor-1"), Some((12.5, 34.75))).await;

    let response = request(&app, Method::GET, "/api/aps/ap-1", None).await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["id"], "ap-1");
    assert_eq!(body["floor_id"], "floor-1");
    assert_eq!(body["position"]["x"], 12.5);
    assert_eq!(body["position"]["y"], 34.75);
    assert_eq!(body["bssids"], json!([]));
}

// Get nonexistent access point.
#[tokio::test]
async fn get_access_point_not_found() {
    let app = setup().await;

    let response = request(&app, Method::GET, "/api/aps/nonexistent", None).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

// -----------------------------------------------------------------------------
// Update access point
// -----------------------------------------------------------------------------

#[tokio::test]
async fn update_access_point_name() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "name": "Updated Access Point"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["id"], "ap-1");
    assert_eq!(body["name"], "Updated Access Point");
}

#[tokio::test]
async fn update_access_point_description() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "description": "Updated Description"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["description"], "Updated Description");
}

#[tokio::test]
async fn update_access_point_clear_description() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "description": null
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert!(body["description"].is_null());
}

#[tokio::test]
async fn update_access_point_floor() {
    let app = setup().await;

    create_test_floor(&app, "floor-1").await;
    create_test_floor(&app, "floor-2").await;

    insert_test_access_point(&app, "ap-1", Some("floor-1"), None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "floor_id": "floor-2"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["floor_id"], "floor-2");
}

#[tokio::test]
async fn update_access_point_clear_floor() {
    let app = setup().await;

    create_test_floor(&app, "floor-1").await;

    insert_test_access_point(&app, "ap-1", Some("floor-1"), None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "floor_id": null
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert!(body["floor_id"].is_null());

    let db_ap = sqlx::query!("SELECT floor_id FROM access_points WHERE id = ?", "ap-1")
        .fetch_one(&app.db)
        .await
        .unwrap();

    assert!(db_ap.floor_id.is_none());
}

#[tokio::test]
async fn update_access_point_position() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, Some((10.0, 20.0))).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "position": {
                "x": 50.0,
                "y": 75.0
            }
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["position"]["x"], 50.0);
    assert_eq!(body["position"]["y"], 75.0);
}

#[tokio::test]
async fn update_access_point_clear_position() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, Some((10.0, 20.0))).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "position": null
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert!(body["position"].is_null());

    let db_ap = sqlx::query!(
        "SELECT position_x, position_y FROM access_points WHERE id = ?",
        "ap-1"
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert!(db_ap.position_x.is_none());
    assert!(db_ap.position_y.is_none());
}

#[tokio::test]
async fn update_access_point_multiple_fields() {
    let app = setup().await;

    create_test_floor(&app, "floor-1").await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "name": "Updated AP",
            "description": "Updated Description",
            "floor_id": "floor-1",
            "position": {
                "x": 25.0,
                "y": 35.0
            }
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["id"], "ap-1");
    assert_eq!(body["name"], "Updated AP");
    assert_eq!(body["description"], "Updated Description");
    assert_eq!(body["floor_id"], "floor-1");
    assert_eq!(body["position"]["x"], 25.0);
    assert_eq!(body["position"]["y"], 35.0);
}

#[tokio::test]
async fn update_access_point_omit_fields() {
    let app = setup().await;

    create_test_floor(&app, "floor-1").await;

    insert_test_access_point(&app, "ap-1", Some("floor-1"), Some((10.0, 20.0))).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "name": "Updated AP"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["name"], "Updated AP");
    assert_eq!(body["description"], "Test Description");
    assert_eq!(body["floor_id"], "floor-1");
    assert_eq!(body["position"]["x"], 10.0);
    assert_eq!(body["position"]["y"], 20.0);
}

#[tokio::test]
async fn update_access_point_replace_bssids() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    // Create an existing BSSID assignment.
    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:01",
        "Old Network",
        "5GHz",
        5180,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "bssids": [
                test_bssid("AA:BB:CC:DD:EE:02"),
                test_bssid("AA:BB:CC:DD:EE:03")
            ]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert_eq!(body["bssids"].as_array().unwrap().len(), 2);

    assert_eq!(body["bssids"][0]["mac"], "AA:BB:CC:DD:EE:02");

    assert_eq!(body["bssids"][1]["mac"], "AA:BB:CC:DD:EE:03");

    // The old BSSID must remain in the database, but be unassigned.
    let old_bssid = sqlx::query!(
        "SELECT access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert!(old_bssid.access_point_id.is_none());

    // Verify that the new BSSIDs are assigned to the access point.
    let assigned_count = sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) AS "count!: i64"
        FROM bssids
        WHERE access_point_id = ?
        "#,
        "ap-1"
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert_eq!(assigned_count, 2);

    // Verify that the old BSSID was not deleted.
    assert_eq!(count_bssids(&app).await, 3);
}

#[tokio::test]
async fn update_access_point_replace_bssids_empty() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:01",
        "Network 1",
        "5GHz",
        5180,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:02",
        "Network 2",
        "2.4GHz",
        2412,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "bssids": []
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = response_json(response).await;

    assert!(body["bssids"].as_array().unwrap().is_empty());

    // All BSSIDs must be unassigned, not deleted.
    let assigned_count = sqlx::query_scalar!(
        r#"
        SELECT COUNT(*) AS "count!: i64"
        FROM bssids
        WHERE access_point_id = ?
        "#,
        "ap-1"
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert_eq!(assigned_count, 0);
    assert_eq!(count_bssids(&app).await, 2);
}

#[tokio::test]
async fn update_access_point_nonexistent_floor() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "floor_id": "nonexistent-floor"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    // The failed update must not modify the existing AP.
    let db_ap = sqlx::query!(
        "SELECT floor_id, name FROM access_points WHERE id = ?",
        "ap-1"
    )
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert!(db_ap.floor_id.is_none());
    assert_eq!(db_ap.name, "Test Access Point");
}

#[tokio::test]
async fn update_access_point_nonexistent() {
    let app = setup().await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/nonexistent-ap",
        Some(json!({
            "name": "Updated AP"
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    assert_eq!(count_access_points(&app).await, 0);
}

#[tokio::test]
async fn delete_access_point() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(&app, Method::DELETE, "/api/aps/ap-1", None).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(count_access_points(&app).await, 0);
}

#[tokio::test]
async fn delete_nonexistent_access_point() {
    let app = setup().await;

    let response = request(&app, Method::DELETE, "/api/aps/nonexistent", None).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_access_point_unlinks_bssids() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:01",
        "Test Network",
        "5GHz",
        5180,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .expect("Failed to create test BSSID");

    let response = request(&app, Method::DELETE, "/api/aps/ap-1", None).await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(count_access_points(&app).await, 0);
    assert_eq!(count_bssids(&app).await, 1);

    let bssid = sqlx::query!(
        "SELECT access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    )
    .fetch_one(&app.db)
    .await
    .expect("Failed to retrieve test BSSID");

    assert_eq!(bssid.access_point_id, None);
}

#[tokio::test]
async fn delete_access_point_with_delete_bssids_false() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:01",
        "Test Network",
        "5GHz",
        5180,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .expect("Failed to create test BSSID");

    let response = request(
        &app,
        Method::DELETE,
        "/api/aps/ap-1?delete_bssids=false",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(count_access_points(&app).await, 0);
    assert_eq!(count_bssids(&app).await, 1);

    let bssid = sqlx::query!(
        "SELECT access_point_id FROM bssids WHERE mac = ?",
        "AA:BB:CC:DD:EE:01"
    )
    .fetch_one(&app.db)
    .await
    .expect("Failed to retrieve test BSSID");

    assert_eq!(bssid.access_point_id, None);
}

#[tokio::test]
async fn delete_access_point_with_delete_bssids_true() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    sqlx::query!(
        r#"
        INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
        VALUES (?, ?, ?, ?, ?)
        "#,
        "AA:BB:CC:DD:EE:01",
        "Test Network",
        "5GHz",
        5180,
        "ap-1"
    )
    .execute(&app.db)
    .await
    .expect("Failed to create test BSSID");

    let response = request(
        &app,
        Method::DELETE,
        "/api/aps/ap-1?delete_bssids=true",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(count_access_points(&app).await, 0);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn delete_access_point_without_bssids() {
    let app = setup().await;

    insert_test_access_point(&app, "ap-1", None, None).await;

    assert_eq!(count_bssids(&app).await, 0);

    let response = request(
        &app,
        Method::DELETE,
        "/api/aps/ap-1?delete_bssids=true",
        None,
    )
    .await;

    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(count_access_points(&app).await, 0);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn create_access_point_normalizes_lowercase_bssid_mac() {
    let app = setup().await;

    let response = request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "bssids": [test_bssid("aa:bb:cc:dd:ee:01")]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = response_json(response).await;
    assert_eq!(body["bssids"][0]["mac"], "AA:BB:CC:DD:EE:01");

    let stored: String = sqlx::query_scalar("SELECT mac FROM bssids")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(stored, "AA:BB:CC:DD:EE:01");
}

#[tokio::test]
async fn create_access_point_rejects_invalid_bssid_mac_before_inserting_ap() {
    let app = setup().await;

    let response = request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "bssids": [test_bssid("not-a-mac")]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(count_access_points(&app).await, 0);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn create_access_point_rejects_case_insensitive_duplicate_bssids_in_request() {
    let app = setup().await;

    let response = request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "Test AP",
            "bssids": [
                test_bssid("aa:bb:cc:dd:ee:01"),
                test_bssid("AA:BB:CC:DD:EE:01")
            ]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(count_access_points(&app).await, 0);
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn create_access_point_reassigns_existing_bssid_with_different_mac_case() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    sqlx::query(
        "INSERT INTO bssids (mac, ssid, band, frequency, access_point_id) VALUES (?, ?, ?, ?, ?)",
    )
    .bind("aa:bb:cc:dd:ee:01")
    .bind("Old Network")
    .bind("2.4GHz")
    .bind(2412_i64)
    .bind("ap-1")
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::POST,
        "/api/aps",
        Some(json!({
            "name": "New AP",
            "bssids": [test_bssid("AA:BB:CC:DD:EE:01")]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = response_json(response).await;
    let new_ap_id = body["id"].as_str().unwrap();
    assert_eq!(body["bssids"][0]["mac"], "AA:BB:CC:DD:EE:01");

    let stored = sqlx::query(
        "SELECT mac, ssid, access_point_id FROM bssids WHERE mac = ?",
    )
    .bind("AA:BB:CC:DD:EE:01")
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert_eq!(
        stored.try_get::<String, _>("mac").unwrap(),
        "AA:BB:CC:DD:EE:01"
    );
    assert_eq!(
        stored.try_get::<String, _>("ssid").unwrap(),
        "Test Network"
    );
    assert_eq!(
        stored
            .try_get::<Option<String>, _>("access_point_id")
            .unwrap()
            .as_deref(),
        Some(new_ap_id)
    );
    assert_eq!(count_access_points(&app).await, 2);
    assert_eq!(count_bssids(&app).await, 1);
}

#[tokio::test]
#[tokio::test]
async fn update_access_point_normalizes_lowercase_bssid_mac() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "bssids": [test_bssid("aa:bb:cc:dd:ee:01")]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response_json(response).await;
    assert_eq!(body["bssids"][0]["mac"], "AA:BB:CC:DD:EE:01");

    let stored: String = sqlx::query_scalar("SELECT mac FROM bssids")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(stored, "AA:BB:CC:DD:EE:01");
}

#[tokio::test]
async fn update_access_point_rejects_invalid_bssid_before_mutating_ap() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "name": "Changed name",
            "bssids": [test_bssid("invalid")]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let stored: String = sqlx::query_scalar("SELECT name FROM access_points WHERE id = ?")
        .bind("ap-1")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(stored, "Test Access Point");
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn update_access_point_rejects_case_insensitive_duplicate_bssids() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-1",
        Some(json!({
            "name": "Changed name",
            "bssids": [
                test_bssid("aa:bb:cc:dd:ee:01"),
                test_bssid("AA:BB:CC:DD:EE:01")
            ]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CONFLICT);

    let stored: String = sqlx::query_scalar("SELECT name FROM access_points WHERE id = ?")
        .bind("ap-1")
        .fetch_one(&app.db)
        .await
        .unwrap();
    assert_eq!(stored, "Test Access Point");
    assert_eq!(count_bssids(&app).await, 0);
}

#[tokio::test]
async fn update_access_point_reassigns_existing_bssid_from_another_ap() {
    let app = setup().await;
    insert_test_access_point(&app, "ap-1", None, None).await;
    insert_test_access_point(&app, "ap-2", None, None).await;

    sqlx::query(
        "INSERT INTO bssids (mac, ssid, band, frequency, access_point_id) VALUES (?, ?, ?, ?, ?)",
    )
    .bind("aa:bb:cc:dd:ee:01")
    .bind("Old Network")
    .bind("2.4GHz")
    .bind(2412_i64)
    .bind("ap-1")
    .execute(&app.db)
    .await
    .unwrap();

    let response = request(
        &app,
        Method::PATCH,
        "/api/aps/ap-2",
        Some(json!({
            "bssids": [test_bssid("AA:BB:CC:DD:EE:01")]
        })),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let stored = sqlx::query(
        "SELECT mac, ssid, access_point_id FROM bssids WHERE mac = ?",
    )
    .bind("AA:BB:CC:DD:EE:01")
    .fetch_one(&app.db)
    .await
    .unwrap();

    assert_eq!(
        stored.try_get::<String, _>("mac").unwrap(),
        "AA:BB:CC:DD:EE:01"
    );
    assert_eq!(
        stored.try_get::<String, _>("ssid").unwrap(),
        "Test Network"
    );
    assert_eq!(
        stored
            .try_get::<Option<String>, _>("access_point_id")
            .unwrap()
            .as_deref(),
        Some("ap-2")
    );
    assert_eq!(count_bssids(&app).await, 1);
}
