//! Handler and compact response types for listing floors.

use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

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
    description = "Returns all registered floors, including their \
                   basic details, floor plan URL and number of \
                   associated access points.",
    responses(
        (status = 200, description = "List of floors", body = FloorsResponse)
    )
)]
/// Lists floors with their floor-plan URL and assigned access-point count.
///
/// # Panics
///
/// This handler is currently a placeholder and panics until the endpoint is implemented.
pub async fn list_floors() -> Json<FloorsResponse> {
    todo!()
}
