//! Handler for uploading or replacing a floor-plan image.

use axum::{body::Bytes, extract::Path, http::StatusCode};

#[utoipa::path(
    put,
    path = "",
    tag = "Floors",
    summary = "Upload floor plan",
    description = "Uploads or replaces the floor plan image for a floor.",
    params(
        ("id" = String, Path, description = "Unique identifier of the floor")
    ),
    request_body(
        content = Vec<u8>,
        content_type = "application/octet-stream",
        description = "Floor plan image binary data"
    ),
    responses(
        (status = 204, description = "Floor plan successfully uploaded"),
        (status = 404, description = "Floor not found"),
        (status = 415, description = "Unsupported media type")
    )
)]
/// Stores the supplied binary image as the floor's floor plan.
///
/// # Panics
///
/// This handler is currently a placeholder and panics until the endpoint is implemented.
pub async fn upload_floor_plan(Path(id): Path<String>, body: Bytes) -> StatusCode {
    todo!()
}
