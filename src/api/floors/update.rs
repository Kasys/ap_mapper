use axum::{Json, extract::Path, http::StatusCode};
use serde::Deserialize;
use serde_with::rust::double_option;
use utoipa::ToSchema;

use crate::api::floors::types::FloorResponse;

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateFloorRequest {
    pub name: Option<String>,

    #[serde(default, with = "double_option")]
    pub description: Option<Option<String>>,

    pub level: Option<i32>,
}

#[utoipa::path(
    patch,
    path = "/{id}",
    tag = "Floors",
    summary = "Update a floor",
    description = "Updates an existing floor. Only the fields \
                   provided in the request are modified. Nullable \
                   fields set to null are cleared. The floor ID \
                   cannot be changed.",
    params(
        ("id" = String, Path, description = "Floor ID")
    ),
    request_body(
        content = UpdateFloorRequest,
        description = "Fields to update"
    ),
    responses(
        (
            status = 200,
            description = "Floor updated successfully",
            body = FloorResponse
        ),
        (
            status = 404,
            description = "Floor not found"
        )
    )
)]
pub async fn update_floor(
    Path(id): Path<String>,
    Json(payload): Json<UpdateFloorRequest>,
) -> Result<(StatusCode, Json<FloorResponse>), StatusCode> {
    todo!()
}
