use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

use crate::api::types::Position;

#[derive(Serialize, ToSchema)]
pub struct AccessPointsResponse {
    pub aps: Vec<AccessPointResponse>,
}

#[derive(Serialize, ToSchema)]
pub struct AccessPointResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub floor_id: Option<String>,
    pub position: Option<Position>,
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
        (status = 200, description = "List access points", body = AccessPointsResponse)
    )
)]
pub async fn list_access_points() -> Json<AccessPointsResponse> {
    todo!()
}
