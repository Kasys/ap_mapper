//! Handler for deleting a floor-plan image.

use axum::{extract::Path, http::StatusCode};

#[utoipa::path(
    delete,
    path = "",
    tag = "Floors",
    summary = "Delete floor plan",
    description = "Deletes the floor plan image associated with a floor.",
    params(
        ("id" = String, Path, description = "Unique identifier of the floor")
    ),
    responses(
        (status = 204, description = "Floor plan successfully deleted"),
        (status = 404, description = "Floor or floor plan not found")
    )
)]
/// Deletes the floor-plan image associated with the requested floor.
///
/// # Panics
///
/// This handler is currently a placeholder and panics until the endpoint is implemented.
pub async fn delete_floor_plan(Path(id): Path<String>) -> StatusCode {
    todo!()
}
