//! Response types for floor resources.
use serde::Serialize;
use utoipa::ToSchema;
use crate::api::aps::types::AccessPointSummary;

/// Complete floor representation with the access points assigned to it.
#[derive(Debug, Serialize, ToSchema)]
pub struct FloorResponse {
    /// Unique identifier of the floor.
    pub id: String,
    /// Display name of the floor.
    pub name: String,
    /// Optional description of the floor.
    pub description: Option<String>,
    /// Level value associated with the floor.
    pub level: i32,
    /// URL of the associated floor-plan image, if one exists.
    pub floor_plan_url: Option<String>,
    /// Access points assigned to this floor.
    pub access_points: Vec<AccessPointSummary>,
}
