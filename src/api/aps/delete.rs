use axum::{extract::Path, http::StatusCode};

#[utoipa::path(
    delete,
    path = "/{id}",
    tag = "Access Points",
    summary = "Delete an access point",
    description = "Deletes an access point and unlinks all associated BSSIDs.",
    params(
        ("id" = String, Path, description = "Access point ID")
    ),
    responses(
        (status = 204, description = "Access point successfully deleted"),
        (status = 404, description = "Access point not found")
    )
)]
pub async fn delete_access_point(Path(id): Path<String>) -> Result<StatusCode, StatusCode> {
    todo!()
}
