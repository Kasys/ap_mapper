//! Handler for deleting floors and optionally their access points.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::api::{
    aps::service as ap_service,
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    floors::plan::storage::{file_path_for_url, remove_staged_file, stage_file},
    state::AppState,
};

/// Options controlling how associated access points and BSSIDs are handled.
#[derive(Debug, Default, Deserialize)]
pub struct DeleteFloorQuery {
    /// Delete access points assigned to the floor instead of unlinking them.
    #[serde(default)]
    pub delete_access_points: bool,
    /// Delete BSSIDs belonging to deleted access points.
    #[serde(default)]
    pub delete_bssids: bool,
}

#[utoipa::path(
    delete,
    path = "/{id}",
    tag = "Floors",
    summary = "Delete a floor",
    description = "Deletes a floor and its floor-plan image. By default, associated access points are preserved and unlinked. Access points can optionally be deleted; their BSSIDs are preserved and unlinked by default, or deleted when delete_bssids=true. delete_bssids=true requires delete_access_points=true.",
    params(
        ("id" = String, Path, description = "Floor ID"),
        ("delete_access_points" = Option<bool>, Query,
            description = "Whether to delete associated access points instead of unlinking them (default: false)"),
        ("delete_bssids" = Option<bool>, Query,
            description = "Whether to delete BSSIDs belonging to deleted access points (default: false); requires delete_access_points=true")
    ),
    responses(
        (
            status = StatusCode::NO_CONTENT,
            description = "Floor successfully deleted"
        ),
        error_codes::FloorNotFound,
        error_codes::InvalidFloorDeletionOptions,
        error_codes::InternalServerError
    )
)]
/// Deletes a floor and handles its access points, BSSIDs, and floor-plan image.
///
/// Database changes are performed in one transaction. If a floor-plan file exists,
/// it is temporarily renamed and restored if the transaction fails. Filesystem and
/// SQLite changes are compensating operations, not a crash-safe atomic transaction.
///
/// # Errors
///
/// Returns an API error if the floor does not exist, the deletion options are
/// inconsistent, or a database or filesystem operation fails.
pub async fn delete_floor(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<DeleteFloorQuery>,
) -> ApiResult<StatusCode> {
    if query.delete_bssids && !query.delete_access_points {
        return Err(ApiError::new(
            ErrorCode::InvalidFloorDeletionOptions,
            "delete_bssids=true requires delete_access_points=true",
        ));
    }

    let mut tx = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin floor deletion transaction: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
    })?;

    let floor = sqlx::query!(
        "SELECT floor_plan_url FROM floors WHERE id = ?",
        &id
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to load floor {id} for deletion: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
    })?;

    let Some(floor) = floor else {
        return Err(ApiError::new(
            ErrorCode::FloorNotFound,
            format!("Floor with ID '{id}' does not exist"),
        ));
    };

    let mut staged_path = None;
    let mut restore_guard = None;
    if let Some(url) = floor.floor_plan_url.as_deref() {
        if let Some(path) = file_path_for_url(&state.floor_plan_dir, url) {
            let staged = stage_file(&path).map_err(|error| {
                tracing::error!("Failed to stage floor-plan file {}: {error}", path.display());
                ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
            })?;
            if let Some((staged_file, restore)) = staged {
                staged_path = Some(staged_file);
                restore_guard = Some(std::mem::DropGuard::new(path, restore));
            }
        }
    }

    if query.delete_access_points {
        let access_point_ids = sqlx::query_scalar!(
            "SELECT id FROM access_points WHERE floor_id = ?",
            &id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!("Failed to list access points for floor {id}: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
        })?;

        for access_point_id in access_point_ids {
            // The IDs were just queried in this transaction, so the result is not needed here.
            let _ = ap_service::delete_access_point(
                &mut tx,
                &access_point_id,
                query.delete_bssids,
            )
            .await
            .map_err(|error| {
                tracing::error!(
                    "Failed to delete access point {access_point_id} for floor {id}: {error}"
                );
                ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
            })?;
        }
    }

    let deleted = sqlx::query!(
        "DELETE FROM floors WHERE id = ? RETURNING id",
        &id
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to delete floor {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
    })?;

    if deleted.is_none() {
        return Err(ApiError::new(
            ErrorCode::FloorNotFound,
            format!("Floor with ID '{id}' does not exist"),
        ));
    }

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit floor deletion: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
    })?;

    if let Some(guard) = restore_guard {
        let _ = std::mem::DropGuard::dismiss(guard);
    }
    if let Some(path) = staged_path {
        remove_staged_file(&path);
    }

    Ok(StatusCode::NO_CONTENT)
}
