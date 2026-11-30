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
pub async fn delete_floor_plan(Path(id): Path<String>) -> StatusCode {
    todo!()
}
