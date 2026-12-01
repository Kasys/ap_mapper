//! Handler for retrieving one access point.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::api::{
    aps::service,
    error::{ApiError, ErrorCode, error_codes},
    state::AppState,
};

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
            status = StatusCode::OK,
            description = "Access point retrieved successfully",
            body = AccessPointResponse
        ),
        error_codes::AccessPointNotFound,
        error_codes::InternalServerError
    )
)]
/// Retrieves the complete access-point representation.
///
/// # Errors
///
/// Returns an API error if the database operation fails or the requested
/// access point does not exist.
pub async fn get_access_point(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<AccessPointResponse>), ApiError> {
    let mut tx = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin access point read transaction: {error}");

        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to retrieve access point",
        )
    })?;

    let access_point = service::get_access_point(&mut tx, &id)
        .await
        .map_err(|error| {
            tracing::error!("Failed to retrieve access point {id}: {error}");

            ApiError::new(
                ErrorCode::InternalServerError,
                "Failed to retrieve access point",
            )
        })?
        .ok_or_else(|| {
            ApiError::new(
                ErrorCode::AccessPointNotFound,
                "The specified access point does not exist",
            )
        })?;

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit access point read transaction: {error}");

        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to retrieve access point",
        )
    })?;

    Ok((StatusCode::OK, Json(access_point)))
}
