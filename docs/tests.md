# **Integration test plan: Access Points**

Test infrastructure in crate::common:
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

Helper functions in crate::common::db_helper
use serde_json::{Value, json};

use crate::common::TestApp;

pub fn test_bssid(mac: &str) -> Value {
    json!({
        "mac": mac,
        "ssid": "Test Network",
        "band": "5GHz",
        "frequency": 5180
    })
}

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

pub async fn count_access_points(app: &TestApp) -> i64 {
    sqlx::query_scalar!(r#"SELECT COUNT(*) AS "count!: i64" FROM access_points"#)
        .fetch_one(&app.db)
        .await
        .expect("Failed to count access points")
}

pub async fn count_bssids(app: &TestApp) -> i64 {
    sqlx::query_scalar!(r#"SELECT COUNT(*) AS "count!: i64" FROM bssids"#)
        .fetch_one(&app.db)
        .await
        .expect("Failed to count BSSIDs")
}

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


You are allowed to add new functions to helpers if needed


The tests should cover the five basic AP endpoints:

- `GET /api/aps` – List access points
- `POST /api/aps` – Create an access point
- `GET /api/aps/{id}` – Get an access point
- `PATCH /api/aps/{id}` – Update an access point
- `DELETE /api/aps/{id}` – Delete an access point

BSSID subresource endpoints (`/api/aps/{id}/bssids/...`) should be tested separately.

## **1. List access points**

**Goal:** Verify that the endpoint returns all access points with their associated metadata.

| Test                     | Expected result                    |
| ------------------------ | ---------------------------------- |
| List with empty database | `200 OK`, empty `aps` array        |
| List one AP              | AP is included with correct fields |
| List multiple APs        | All APs are included               |
| AP without floor         | `floor_id` is `null`               |
| AP without position      | `position` is `null`               |
| AP with position         | Correct coordinates                |
| AP with BSSIDs           | Correct `bssid_count`              |
| AP without BSSIDs        | `bssid_count` is `0`               |

## **2. Create access point**

**Goal:** Verify creation of APs and their optional relationships.

| Test                                   | Expected result                   |
| -------------------------------------- | --------------------------------- |
| Create with name only                  | `201 Created`, empty BSSID list   |
| Create with description                | Description is stored             |
| Create with floor                      | Floor assignment is stored        |
| Create with position                   | Coordinates are stored            |
| Create with BSSIDs                     | BSSIDs are created and associated |
| Create with all optional fields        | All fields are returned correctly |
| Create with nonexistent floor          | `404 Not Found`                   |
| Create with duplicate BSSID            | `409 Conflict`                    |
| Create with duplicate BSSID in request | `409 Conflict`                    |
| Create without required name           | Request is rejected               |

Also verify that failed creation does not leave partially created records in the database.

## **3. Get access point**

**Goal:** Verify retrieval of an AP, including its associated BSSIDs.

| Test                           | Expected result                    |
| ------------------------------ | ---------------------------------- |
| Get existing AP                | `200 OK`, correct AP data          |
| Get AP with BSSIDs             | All associated BSSIDs are returned |
| Get AP without BSSIDs          | Empty BSSID array                  |
| Get AP with floor and position | Correct values are returned        |
| Get nonexistent AP             | `404 Not Found`                    |

## **4. Update access point**

**Goal:** Verify partial updates and the distinction between omitted and explicitly cleared fields.

| Test                                | Expected result                  |
| ----------------------------------- | -------------------------------- |
| Update name                         | New name is stored               |
| Update description                  | New description is stored        |
| Clear description with `null`       | Description becomes `null`       |
| Update floor assignment             | New floor is assigned            |
| Clear floor with `null`             | Floor assignment is removed      |
| Update position                     | New coordinates are stored       |
| Clear position with `null`          | Both coordinates become `null`   |
| Update multiple fields              | All changes are applied          |
| Omit fields                         | Existing values remain unchanged |
| Replace BSSID list                  | Old assignments are replaced     |
| Replace BSSID list with empty array | All BSSIDs are unassigned        |
| Update with nonexistent floor       | `404 Not Found`                  |
| Update nonexistent AP               | Verify documented behavior       |

For BSSID replacement, also verify that old BSSID records are not accidentally deleted if the intended behavior is only to remove their assignments.

**Important:** Test the three states of nullable patch fields:

1. Field omitted – keep existing value.
2. Field set to `null` – clear existing value.
3. Field set to a value – update existing value.

## **5. Delete access point**

**Goal:** Verify deletion and the handling of associated BSSIDs.

| Test                              | Expected result                      |
| --------------------------------- | ------------------------------------ |
| Delete existing AP                | `204 No Content`                     |
| Delete nonexistent AP             | `404 Not Found`                      |
| Delete without `delete_bssids`    | AP is deleted, BSSIDs are unlinked   |
| Delete with `delete_bssids=false` | AP is deleted, BSSIDs are unlinked   |
| Delete with `delete_bssids=true`  | AP and associated BSSIDs are deleted |
| Delete AP without BSSIDs          | Successful deletion                  |

For the relationship tests, verify the actual database state after deletion, not just the HTTP response.

## **6. Suggested test file structure**

Keep the tests grouped by endpoint:

```
tests/
├── common/
│   └── mod.rs
├── api.rs
└── api/
    └── aps.rs
```

Inside `aps.rs`, use one test function per scenario:

```
#[tokio::test]
async fn list_access_points_empty() { ... }

#[tokio::test]
async fn create_access_point() { ... }

#[tokio::test]
async fn get_access_point() { ... }

#[tokio::test]
async fn update_access_point() { ... }

#[tokio::test]
async fn delete_access_point() { ... }
```

These are illustrative names; split them into additional functions for the individual cases above.

## **7. Implementation order**

I recommend implementing the tests in this order:

1. **Test infrastructure**

   In-memory database, migrations, test router and HTTP request helpers.
2. **GET list**

   Start with simple read-only tests and verify the response structure.
3. **POST create**

   Introduce fixtures for floors and BSSIDs.
4. **GET by ID**

   Verify retrieval and BSSID relationships.
5. **PATCH update**

   Focus on partial updates, nullable fields and BSSID replacement.
6. **DELETE**

   Finish with deletion and foreign-key behavior.

## **Testing principles**

- Give every test its own in-memory database.
- Use the actual application router, without starting a network listener.
- Insert prerequisite floors and other fixtures directly into the database where appropriate.
- Test through HTTP requests and assert both response data and relevant database state.
- Assert the documented status codes and response formats.
- Avoid testing implementation details such as which SQL query was executed.

This gives you a solid integration test suite for the basic AP API without mixing in the separate BSSID and floor endpoint tests.