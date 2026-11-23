use axum::{Json, extract::Path, http::StatusCode};
use serde::Deserialize;
use serde_with::rust::double_option;
use utoipa::ToSchema;

use crate::api::{aps::types::AccessPointResponse, bssids::types::Bssid, types::Position};

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateAccessPointRequest {
    pub name: Option<String>,

    #[serde(default, with = "double_option")]
    pub description: Option<Option<String>>,

    #[serde(default, with = "double_option")]
    pub floor_id: Option<Option<String>>,

    #[serde(default, with = "double_option")]
    pub position: Option<Option<Position>>,

    pub bssids: Option<Vec<Bssid>>,
}

#[utoipa::path(
    patch,
    path = "/{id}",
    tag = "Access Points",
    summary = "Update an access point",
    description = "Updates an existing access point. Only the fields \
                   provided in the request are modified. Nullable fields \
                   set to null are cleared. The access point ID cannot \
                   be changed.",
    params(
        ("id" = String, Path, description = "Access point ID")
    ),
    request_body(
        content = UpdateAccessPointRequest,
        description = "Fields to update"
    ),
    responses(
        (
            status = 200,
            description = "Access point updated successfully",
            body = AccessPointResponse
        ),
        (
            status = 404,
            description = "Access point not found"
        )
    )
)]
pub async fn update_access_point(
    Path(id): Path<String>,
    Json(payload): Json<UpdateAccessPointRequest>,
) -> Result<(StatusCode, Json<AccessPointResponse>), StatusCode> {
    todo!()
}
