//! Handler and compact response types for listing floors.

use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use utoipa::ToSchema;

use crate::api::{
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    state::AppState,
};

/// Collection response containing all floors.
#[derive(Serialize, ToSchema)]
pub struct FloorsResponse {
    /// Compact floor summaries.
    pub floors: Vec<FloorListItem>,
}

/// Floor summary returned by the collection endpoint.
#[derive(Serialize, ToSchema)]
pub struct FloorListItem {
    /// Unique identifier of the floor.
    pub id: String,
    /// Display name of the floor.
    pub name: String,
    /// Optional description of the floor.
    pub description: Option<String>,
    /// Level value associated with the floor.
    pub level: i32,
    /// Number of access points assigned to the floor.
    pub ap_count: usize,
    /// URL of the associated floor-plan image, if one exists.
    pub floor_plan_url: Option<String>,
}

#[utoipa::path(
    get,
    path = "",
    tag = "Floors",
    summary = "List floors",
    description = "Returns all registered floors, ordered by name and then level, including their floor plan URL and number of associated access points.",
    responses(
        (
            status = StatusCode::OK,
            description = "List of floors",
            body = FloorsResponse
        ),
        error_codes::InternalServerError
    )
)]
/// Lists floors with their floor-plan URL and assigned access-point count.
///
/// Floors are ordered by name ascending and then level ascending. IDs provide
/// deterministic ordering when both the name and level are equal.
///
/// # Errors
///
/// Returns an API error if the database query fails.
pub async fn list_floors(
    State(state): State<AppState>,
) -> ApiResult<(StatusCode, Json<FloorsResponse>)> {
    let rows = sqlx::query!(
        r#"
        SELECT
            f.id,
            f.name,
            f.description,
            f.level,
            f.floor_plan_url,
            COUNT(ap.id) AS "ap_count: i64"
        FROM floors f
        LEFT JOIN access_points ap ON ap.floor_id = f.id
        GROUP BY f.id
        ORDER BY f.name ASC, f.level ASC, f.id ASC
        "#
    )
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Failed to list floors: {error}");
        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to retrieve floors",
        )
    })?;

    let floors = rows
        .into_iter()
        .map(|row| FloorListItem {
            id: row.id,
            name: row.name,
            description: row.description,
            level: row.level,
            ap_count: row.ap_count as usize,
            floor_plan_url: row.floor_plan_url,
        })
        .collect();

    Ok((
        StatusCode::OK,
        Json(FloorsResponse { floors }),
    ))
}
