//! Handler and response types for listing access points.

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use utoipa::ToSchema;

use crate::api::{
    error::{ApiError, ErrorCode, error_codes},
    state::AppState,
    types::Position,
};

/// Response containing all registered access points.
#[derive(Serialize, ToSchema)]
pub struct AccessPointsResponse {
    /// List of registered access points.
    pub aps: Vec<AccessPointListItem>,
}

/// Summary of an access point for list responses.
#[derive(Serialize, ToSchema)]
pub struct AccessPointListItem {
    /// Unique identifier of the access point.
    pub id: String,

    /// Name of the access point.
    pub name: String,

    /// Optional description of the access point.
    pub description: Option<String>,

    /// ID of the floor the access point is assigned to.
    pub floor_id: Option<String>,

    /// Position of the access point on its assigned floor.
    pub position: Option<Position>,

    /// Number of BSSIDs associated with the access point.
    pub bssid_count: usize,
}

#[utoipa::path(
    get,
    path = "",
    tag = "Access Points",
    summary = "List access points",
    description = "Returns all registered access points, including their \
                   floor assignment, position and number of associated BSSIDs.",
    responses(
        (
            status = StatusCode::OK,
            description = "List access points",
            body = AccessPointsResponse
        ),
        error_codes::InternalServerError
    )
)]
/// Lists access points with their floor assignment, position, and BSSID count.
///
/// # Errors
///
/// Returns an API error if the database query fails.
pub async fn list_access_points(
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<AccessPointsResponse>), ApiError> {
    let rows = sqlx::query!(
        r#"
        SELECT
            ap.id,
            ap.name,
            ap.description,
            ap.floor_id,
            ap.position_x AS "position_x: f32",
            ap.position_y AS "position_y: f32",
            COUNT(b.mac) AS "bssid_count: i64"
        FROM access_points ap
        LEFT JOIN bssids b ON b.access_point_id = ap.id
        GROUP BY ap.id
        "#
    )
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Failed to list access points: {error}");

        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to retrieve access points",
        )
    })?;

    let aps = rows
        .into_iter()
        .map(|row| AccessPointListItem {
            id: row.id,
            name: row.name,
            description: row.description,
            floor_id: row.floor_id,
            position: match (row.position_x, row.position_y) {
                (Some(x), Some(y)) => Some(Position { x, y }),
                _ => None,
            },
            bssid_count: row.bssid_count as usize,
        })
        .collect();

    Ok((StatusCode::OK, Json(AccessPointsResponse { aps })))
}
