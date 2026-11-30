use serde::Serialize;
use utoipa::ToSchema;

use crate::api::{bssids::types::Bssid, types::Position};

#[derive(Debug, Serialize, ToSchema)]
/// Represents an access point, including its configuration and associated BSSIDs.
pub struct AccessPointResponse {
    /// Unique identifier of the access point.
    pub id: String,

    /// Name of the access point.
    pub name: String,

    /// Optional description of the access point.
    #[schema(nullable = true)]
    pub description: Option<String>,

    /// ID of the floor the access point is assigned to.
    #[schema(nullable = true)]
    pub floor_id: Option<String>,

    /// Position of the access point on the floor plan.
    #[schema(nullable = true)]
    pub position: Option<Position>,

    /// BSSIDs associated with this access point.
    pub bssids: Vec<Bssid>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AccessPointSummary {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub position: Option<Position>,
}
