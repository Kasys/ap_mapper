//! Handler and request type for updating floors.

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_with::rust::double_option;
use utoipa::ToSchema;

use crate::api::{
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    floors::{service, types::FloorResponse},
    state::AppState,
};

/// Fields that may be changed on an existing floor.
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateFloorRequest {
    /// Replacement floor name; omitted values leave the name unchanged.
    pub name: Option<String>,

    /// Description patch: omitted preserves it and null clears it.
    #[serde(default, with = "double_option")]
    pub description: Option<Option<String>>,

    /// Replacement level value; omitted values leave the level unchanged.
    pub level: Option<i32>,
}

#[utoipa::path(
    patch,
    path = "/{id}",
    tag = "Floors",
    summary = "Update a floor",
    description = "Updates an existing floor. Only the fields provided in the request are modified. Nullable fields set to null are cleared. The floor ID cannot be changed.",
    params(
        ("id" = String, Path, description = "Floor ID")
    ),
    request_body(
        content = UpdateFloorRequest,
        description = "Fields to update"
    ),
    responses(
        (
            status = StatusCode::OK,
            description = "Floor updated successfully",
            body = FloorResponse
        ),
        error_codes::FloorNotFound,
        error_codes::InternalServerError
    )
)]
/// Applies the supplied changes to a floor and returns the updated resource.
///
/// # Errors
///
/// Returns an API error if the database operation fails or the floor does not exist.
pub async fn update_floor(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateFloorRequest>,
) -> ApiResult<(StatusCode, Json<FloorResponse>)> {
    let mut tx = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin floor update transaction: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to update floor")
    })?;

    let current = sqlx::query!(
        r#"
        SELECT
            name,
            description,
            level as "level: i32"
        FROM floors
        WHERE id = ?
        "#,
        &id
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to retrieve floor before update: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to update floor")
    })?
    .ok_or_else(|| {
        ApiError::new(
            ErrorCode::FloorNotFound,
            format!("Floor with ID '{id}' does not exist"),
        )
    })?;

    let name = payload.name.unwrap_or(current.name);
    let description = payload.description.unwrap_or(current.description);
    let level = payload.level.unwrap_or(current.level);

    sqlx::query!(
        r#"
        UPDATE floors
        SET name = ?, description = ?, level = ?
        WHERE id = ?
        "#,
        name,
        description,
        level,
        &id
    )
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to update floor {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to update floor")
    })?;

    let floor = service::get_floor(&mut tx, &id)
        .await
        .map_err(|error| {
            tracing::error!("Failed to retrieve updated floor {id}: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to update floor")
        })?
        .ok_or_else(|| {
            ApiError::new(
                ErrorCode::InternalServerError,
                "Failed to retrieve updated floor",
            )
        })?;

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit floor update: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to update floor")
    })?;

    Ok((StatusCode::OK, Json(floor)))
}
