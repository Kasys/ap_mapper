use axum::{Json, http::StatusCode};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::api::floors::types::FloorResponse;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateFloorRequest {
    pub name: String,
    pub description: Option<String>,
    pub level: i32,
}

#[utoipa::path(
    post,
    path = "",
    tag = "Floors",
    summary = "Create a floor",
    description = "Creates a new floor. The floor ID is generated automatically.",
    request_body(
        content = CreateFloorRequest,
        description = "Floor information"
    ),
    responses(
        (
            status = 201,
            description = "Floor created successfully",
            body = FloorResponse
        )
    )
)]
pub async fn create_floor(
    Json(payload): Json<CreateFloorRequest>,
) -> Result<(StatusCode, Json<FloorResponse>), StatusCode> {
    todo!()
}
