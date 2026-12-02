//! Handler for deleting floors and optionally their access points.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::api::{
    error::{ApiError, ApiResult, ErrorCode, error_codes},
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
    description = "Deletes a floor and its floor-plan reference. By default, associated access points are preserved and unlinked. Access points can optionally be deleted; their BSSIDs are preserved and unlinked by default, or deleted when delete_bssids=true. delete_bssids=true requires delete_access_points=true.",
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
/// Deletes a floor and handles its access points and BSSIDs according to the query options.
///
/// The database changes are performed in one transaction. The current application
/// stores only the floor-plan URL in the database; deleting the floor removes that
/// reference. Binary floor-plan storage is not implemented yet.
///
/// # Errors
///
/// Returns an API error if the floor does not exist, the deletion options are
/// inconsistent, or a database operation fails.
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

    let exists = sqlx::query_scalar!(
        "SELECT id FROM floors WHERE id = ?",
        &id
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to check floor existence: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
    })?;

    if exists.is_none() {
        return Err(ApiError::new(
            ErrorCode::FloorNotFound,
            format!("Floor with ID '{id}' does not exist"),
        ));
    }

    if query.delete_access_points {
        if query.delete_bssids {
            sqlx::query!(
                r#"
                DELETE FROM bssids
                WHERE access_point_id IN (
                    SELECT id FROM access_points WHERE floor_id = ?
                )
                "#,
                &id
            )
            .execute(&mut *tx)
            .await
            .map_err(|error| {
                tracing::error!("Failed to delete BSSIDs for floor {id}: {error}");
                ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
            })?;
        }

        sqlx::query!(
            "DELETE FROM access_points WHERE floor_id = ?",
            &id
        )
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!("Failed to delete access points for floor {id}: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
        })?;
    }

    sqlx::query!("DELETE FROM floors WHERE id = ?", &id)
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!("Failed to delete floor {id}: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
        })?;

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit floor deletion: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete floor")
    })?;

    Ok(StatusCode::NO_CONTENT)
}
