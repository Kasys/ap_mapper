//! Handler for deleting a floor-plan image.

use axum::{
    extract::{Path, State},
    http::StatusCode,
};

use crate::api::{
    error::{ApiError, ApiErrorResponse, ApiResult, ErrorCode, error_codes},
    floors::plan::storage::{file_path_for_url, remove_staged_file, stage_file},
    state::AppState,
};

#[utoipa::path(
    delete,
    path = "",
    tag = "Floors",
    summary = "Delete floor plan",
    description = "Deletes the floor plan image associated with a floor. If its file is already missing, the stored reference is still cleared.",
    params(
        ("id" = String, Path, description = "Unique identifier of the floor")
    ),
    responses(
        (status = StatusCode::NO_CONTENT, description = "Floor plan successfully deleted"),
        (status = StatusCode::NOT_FOUND, description = "The specified floor or floor plan does not exist", body = ApiErrorResponse, content_type = "application/problem+json"),
        error_codes::InternalServerError
    )
)]
/// Deletes the floor-plan image associated with the requested floor.
///
/// If the database reference exists but its file is already missing, the reference
/// is still cleared and the operation succeeds.
pub async fn delete_floor_plan(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin floor-plan deletion transaction for floor {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor plan")
    })?;

    let floor = sqlx::query!(
        "SELECT floor_plan_url FROM floors WHERE id = ?",
        &id
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to load floor {id} for floor-plan deletion: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor plan")
    })?;

    let Some(floor) = floor else {
        return Err(ApiError::new(
            ErrorCode::FloorNotFound,
            format!("Floor with ID '{id}' does not exist"),
        ));
    };

    let Some(url) = floor.floor_plan_url else {
        return Err(ApiError::new(
            ErrorCode::FloorPlanNotFound,
            format!("Floor '{id}' does not have a floor plan"),
        ));
    };

    let mut staged_path = None;
    let mut restore_guard = None;
    if let Some(path) = file_path_for_url(&state.floor_plan_dir, &url) {
        let staged = stage_file(&path).map_err(|error| {
            tracing::error!("Failed to stage floor-plan file {}: {error}", path.display());
            ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor plan")
        })?;
        if let Some((staged_file, restore)) = staged {
            staged_path = Some(staged_file);
            restore_guard = Some(std::mem::DropGuard::new(path, restore));
        }
    }

    sqlx::query!(
        "UPDATE floors SET floor_plan_url = NULL WHERE id = ?",
        &id
    )
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to clear floor-plan URL for floor {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor plan")
    })?;

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit floor-plan deletion for floor {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor plan")
    })?;

    if let Some(guard) = restore_guard {
        let _ = std::mem::DropGuard::dismiss(guard);
    }
    if let Some(path) = staged_path {
        remove_staged_file(&path);
    }

    Ok(StatusCode::NO_CONTENT)
}
