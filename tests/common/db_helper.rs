//! Database fixtures and assertions shared by API integration tests.

use serde_json::{Value, json};

use crate::common::TestApp;

/// Builds the JSON representation used for test BSSID requests.
pub fn test_bssid(mac: &str) -> Value {
    json!({
        "mac": mac,
        "ssid": "Test Network",
        "band": "5GHz",
        "frequency": 5180
    })
}

/// Inserts a floor fixture with the supplied ID.
///
/// # Panics
///
/// Panics if the fixture cannot be inserted.
pub async fn create_test_floor(app: &TestApp, id: &str) {
    sqlx::query!(
        "INSERT INTO floors (id, name, level) VALUES (?, ?, ?)",
        id,
        "Test Floor",
        0
    )
    .execute(&app.db)
    .await
    .expect("Failed to create test floor");
}

/// Returns the number of access-point records in the test database.
///
/// # Panics
///
/// Panics if the count query fails.
pub async fn count_access_points(app: &TestApp) -> i64 {
    sqlx::query_scalar!(r#"SELECT COUNT(*) AS "count!: i64" FROM access_points"#)
        .fetch_one(&app.db)
        .await
        .expect("Failed to count access points")
}

/// Returns the number of BSSID records in the test database.
///
/// # Panics
///
/// Panics if the count query fails.
pub async fn count_bssids(app: &TestApp) -> i64 {
    sqlx::query_scalar!(r#"SELECT COUNT(*) AS "count!: i64" FROM bssids"#)
        .fetch_one(&app.db)
        .await
        .expect("Failed to count BSSIDs")
}

/// Inserts an access-point fixture with an optional floor and position.
///
/// # Panics
///
/// Panics if the fixture cannot be inserted.
pub async fn insert_test_access_point(
    app: &TestApp,
    id: &str,
    floor_id: Option<&str>,
    position: Option<(f64, f64)>,
) {
    sqlx::query!(
        r#"
        INSERT INTO access_points (id, name, description, floor_id, position_x, position_y)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
        id,
        "Test Access Point",
        Some("Test Description"),
        floor_id,
        position.map(|p| p.0),
        position.map(|p| p.1),
    )
    .execute(&app.db)
    .await
    .expect("Failed to create test access point");
}
