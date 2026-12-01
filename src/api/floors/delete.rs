//! Handler for deleting floors.

use axum::{extract::Path, http::StatusCode};

#[utoipa::path(
    delete,
    path = "/{id}",
    tag = "Floors",
    summary = "Delete a floor",
    description = "Deletes a floor and unlinks all associated access points.",
    params(
        ("id" = String, Path, description = "Floor ID")
    ),
    responses(
        (status = 204, description = "Floor successfully deleted"),
        (status = 404, description = "Floor not found")
    )
)]
/// Deletes a floor and clears the floor assignment of its access points.
///
/// # Panics
///
/// This handler is currently a placeholder and panics until the endpoint is implemented.
pub async fn delete_floor(Path(id): Path<String>) -> Result<StatusCode, StatusCode> {
    todo!()
}
