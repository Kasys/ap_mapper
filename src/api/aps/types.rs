//! Response types for access-point resources.
use serde::Serialize;
use utoipa::ToSchema;
use crate::api::{bssids::types::Bssid, types::Position};

/// Complete access-point representation, including its assigned BSSIDs.
#[derive(Debug, Serialize, ToSchema)]
pub struct AccessPointResponse {
    /// Unique identifier of the access point.
    pub id: String,
    /// Name of the access point.
    pub name: String,
    /// Optional description of the access point.
    #[schema(nullable = true)]
    pub description: Option<String>,
    /// ID of the assigned floor, if any.
    #[schema(nullable = true)]
    pub floor_id: Option<String>,
    /// Position on the floor plan, if set.
    #[schema(nullable = true)]
    pub position: Option<Position>,
    /// BSSIDs associated with this access point.
    pub bssids: Vec<Bssid>,
}

/// Compact access-point representation embedded in other resources.
#[derive(Debug, Serialize, ToSchema)]
pub struct AccessPointSummary {
    /// Unique identifier of the access point.
    pub id: String,
    /// Name of the access point.
    pub name: String,
    /// Optional description of the access point.
    pub description: Option<String>,
    /// Position on the assigned floor plan, if set.
    pub position: Option<Position>,
}
