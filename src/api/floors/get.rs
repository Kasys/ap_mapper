//! Handler for retrieving a floor.

use axum::{Json, extract::Path, http::StatusCode};

use crate::api::floors::types::FloorResponse;

#[utoipa::path(
    get,
    path = "/{id}",
    tag = "Floors",
    summary = "Get a floor",
    description = "Retrieves a floor by its ID, including its \
                   associated access points.",
    params(
        (
            "id" = String,
            Path,
            description = "Unique identifier of the floor"
        )
    ),
    responses(
        (
            status = 200,
            description = "Floor retrieved successfully",
            body = FloorResponse
        ),
        (
            status = 404,
            description = "Floor not found"
        )
    )
)]
/// Retrieves a floor together with the access points assigned to it.
///
/// # Panics
///
/// This handler is currently a placeholder and panics until the endpoint is implemented.
pub async fn get_floor(Path(id): Path<String>) -> Result<Json<FloorResponse>, StatusCode> {
    todo!()
}
