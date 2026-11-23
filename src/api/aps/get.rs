use axum::{Json, extract::Path, http::StatusCode};

use crate::api::aps::types::AccessPointResponse;

#[utoipa::path(
    get,
    path = "/{id}",
    tag = "Access Points",
    summary = "Get an access point",
    description = "Retrieves an access point by its ID, including its \
                   associated BSSIDs.",
    params(
        (
            "id" = String,
            Path,
            description = "Unique identifier of the access point"
        )
    ),
    responses(
        (
            status = 200,
            description = "Access point retrieved successfully",
            body = AccessPointResponse
        ),
        (
            status = 404,
            description = "Access point not found"
        )
    )
)]
pub async fn get_access_point(
    Path(id): Path<String>,
) -> Result<Json<AccessPointResponse>, StatusCode> {
    todo!()
}
