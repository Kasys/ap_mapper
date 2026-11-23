use axum::{Json, http::StatusCode};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::api::{aps::types::AccessPointResponse, bssids::types::Bssid, types::Position};

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAccessPointRequest {
    pub name: String,
    pub description: Option<String>,
    pub floor_id: Option<String>,
    pub position: Option<Position>,
    pub bssids: Option<Vec<Bssid>>,
}

#[utoipa::path(
    post,
    path = "",
    tag = "Access Points",
    summary = "Create an access point",
    description = "Creates a new access point. The access point ID is \
                   generated automatically. Optionally, BSSIDs can be \
                   provided and associated with the access point during creation.",
    request_body(
        content = CreateAccessPointRequest,
        description = "Access point information"
    ),
    responses(
        (
            status = 201,
            description = "Access point created successfully",
            body = AccessPointResponse
        )
    )
)]
pub async fn create_access_point(
    Json(payload): Json<CreateAccessPointRequest>,
) -> Result<(StatusCode, Json<AccessPointResponse>), StatusCode> {
    todo!()
}
