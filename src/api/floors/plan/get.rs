//! Handler for retrieving a floor-plan image.

use axum::{extract::Path, http::StatusCode, response::Response};

#[utoipa::path(
    get,
    path = "",
    tag = "Floors",
    summary = "Get floor plan",
    description = "Retrieves the floor plan image for a floor.",
    params(
        ("id" = String, Path, description = "Unique identifier of the floor")
    ),
    responses(
        (status = 200, description = "Floor plan image successfully retrieved",
            content_type = "application/octet-stream",
            body = Vec<u8>
        ),
        (status = 404, description = "Floor or floor plan not found")
    )
)]
/// Returns the binary floor-plan image associated with the requested floor.
///
/// # Panics
///
/// This handler is currently a placeholder and panics until the endpoint is implemented.
pub async fn get_floor_plan(Path(id): Path<String>) -> Result<Response, StatusCode> {
    todo!()
}
