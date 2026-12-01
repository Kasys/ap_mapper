//! Handler and request type for creating floors.

use axum::{Json, http::StatusCode};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::api::floors::types::FloorResponse;

/// Input used to create a floor.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateFloorRequest {
    /// Display name of the floor.
    pub name: String,
    /// Optional description of the floor.
    pub description: Option<String>,
    /// Level value associated with the floor.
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
/// Creates a floor and returns its resource representation.
///
/// # Panics
///
/// This handler is currently a placeholder and panics until the endpoint is implemented.
pub async fn create_floor(
    Json(payload): Json<CreateFloorRequest>,
) -> Result<(StatusCode, Json<FloorResponse>), StatusCode> {
    todo!()
}
