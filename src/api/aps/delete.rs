//! Handler for deleting an access point.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::api::{
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct DeleteAccessPointQuery {
    /// Whether to delete associated BSSIDs instead of unlinking them.
    #[serde(default)]
    pub delete_bssids: bool,
}

#[utoipa::path(
    delete,
    path = "/{id}",
    tag = "Access Points",
    summary = "Delete an access point",
    description = "Deletes an access point and unlinks all associated BSSIDs. Optionally, associated BSSIDs can be deleted instead.",
    params(
        ("id" = String, Path, description = "Access point ID"),
        ("delete_bssids" = Option<bool>, Query,
            description = "Whether to delete associated BSSIDs instead of unlinking them")
    ),
    responses(
        (
            status = StatusCode::NO_CONTENT,
            description = "Access point successfully deleted"
        ),
        error_codes::AccessPointNotFound,
        error_codes::InternalServerError
    )
)]
/// Deletes an access point and either unlinks or deletes its BSSIDs.
///
/// The operation is transactional: a failure does not leave the AP partially
/// deleted or its BSSID handling partially applied.
///
/// # Errors
///
/// Returns an API error if the transaction fails or the access point does not exist.
pub async fn delete_access_point(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<DeleteAccessPointQuery>,
) -> ApiResult<StatusCode> {
    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin access point deletion transaction: {error}");

        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to delete access point",
        )
    })?;

    if query.delete_bssids {
        sqlx::query!(
            r#"
            DELETE FROM bssids
            WHERE access_point_id = ?
            "#,
            id
        )
        .execute(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Failed to delete associated BSSIDs: {error}");

            ApiError::new(
                ErrorCode::InternalServerError,
                "Failed to delete access point",
            )
        })?;
    }

    let result = sqlx::query!(
        r#"
        DELETE FROM access_points
        WHERE id = ?
        RETURNING id
        "#,
        id
    )
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| {
        tracing::error!("Failed to delete access point: {error}");

        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to delete access point",
        )
    })?;

    if result.is_none() {
        return Err(ApiError::new(
            ErrorCode::AccessPointNotFound,
            format!("Access point with ID '{id}' does not exist"),
        ));
    }

    transaction.commit().await.map_err(|error| {
        tracing::error!("Failed to commit access point deletion: {error}");

        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to delete access point",
        )
    })?;

    Ok(StatusCode::NO_CONTENT)
}
