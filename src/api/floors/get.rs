//! Handler for retrieving a floor.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::api::{
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    floors::{service, types::FloorResponse},
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/{id}",
    tag = "Floors",
    summary = "Get a floor",
    description = "Retrieves a floor by its ID, including its associated access points.",
    params(
        (
            "id" = String,
            Path,
            description = "Unique identifier of the floor"
        )
    ),
    responses(
        (
            status = StatusCode::OK,
            description = "Floor retrieved successfully",
            body = FloorResponse
        ),
        error_codes::FloorNotFound,
        error_codes::InternalServerError
    )
)]
/// Retrieves a floor together with the access points assigned to it.
///
/// # Errors
///
/// Returns an API error if the database operation fails or the floor does not exist.
pub async fn get_floor(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<(StatusCode, Json<FloorResponse>)> {
    let mut tx = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin floor read transaction: {error}");
        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to retrieve floor",
        )
    })?;

    let floor = service::get_floor(&mut tx, &id)
        .await
        .map_err(|error| {
            tracing::error!("Failed to retrieve floor {id}: {error}");
            ApiError::new(
                ErrorCode::InternalServerError,
                "Failed to retrieve floor",
            )
        })?
        .ok_or_else(|| {
            ApiError::new(
                ErrorCode::FloorNotFound,
                format!("Floor with ID '{id}' does not exist"),
            )
        })?;

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit floor read transaction: {error}");
        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to retrieve floor",
        )
    })?;

    Ok((StatusCode::OK, Json(floor)))
}
