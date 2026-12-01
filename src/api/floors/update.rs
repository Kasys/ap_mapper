//! Handler and request type for updating floors.

use axum::{Json, extract::Path, http::StatusCode};
use serde::Deserialize;
use serde_with::rust::double_option;
use utoipa::ToSchema;

use crate::api::floors::types::FloorResponse;

/// Fields that may be changed on an existing floor.
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateFloorRequest {
    /// Replacement floor name; omitted values leave the name unchanged.
    pub name: Option<String>,

    /// Description patch: omitted preserves it and null clears it.
    #[serde(default, with = "double_option")]
    pub description: Option<Option<String>>,

    /// Replacement level value; omitted values leave the level unchanged.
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
/// Applies the supplied changes to a floor and returns the updated resource.
///
/// # Panics
///
/// This handler is currently a placeholder and panics until the endpoint is implemented.
pub async fn update_floor(
    Path(id): Path<String>,
    Json(payload): Json<UpdateFloorRequest>,
) -> Result<(StatusCode, Json<FloorResponse>), StatusCode> {
    todo!()
}
