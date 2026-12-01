//! Handler for unassigning or deleting a BSSID from an access point.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::api::{
    bssids::types::normalize_mac,
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct DeleteBssidQuery {
    /// Whether to delete the BSSID record instead of only unassigning it.
    #[serde(default)]
    pub delete_bssid: bool,
}

#[utoipa::path(
    delete,
    path = "/{bssid}",
    tag = "Access Points",
    summary = "Delete or unassign a BSSID",
    description = "Removes a BSSID assignment from an access point. By default, the BSSID record is preserved. The record can optionally be deleted instead.",
    params(
        ("id" = String, Path, description = "Access point ID"),
        ("bssid" = String, Path, description = "BSSID MAC address"),
        ("delete_bssid" = Option<bool>, Query,
            description = "Whether to delete the BSSID record instead of only unassigning it")
    ),
    responses(
        (status = StatusCode::NO_CONTENT, description = "BSSID successfully unassigned or deleted"),
        error_codes::InvalidBssidMac,
        error_codes::BssidAssignmentNotFound,
        error_codes::InternalServerError
    )
)]
/// Removes the BSSID assignment, optionally deleting the BSSID record as well.
///
/// # Errors
///
/// Returns an API error for an invalid MAC address, a missing assignment,
/// or a database failure.
pub async fn delete_bssid(
    State(state): State<AppState>,
    Path((id, bssid)): Path<(String, String)>,
    Query(query): Query<DeleteBssidQuery>,
) -> ApiResult<StatusCode> {
    let mac = normalize_mac(&bssid).ok_or_else(|| {
        ApiError::new(ErrorCode::InvalidBssidMac, format!("'{bssid}' is not a valid MAC address"))
    })?;

    let result = if query.delete_bssid {
        sqlx::query!(
            r#"
            DELETE FROM bssids
            WHERE mac = ? COLLATE NOCASE
              AND access_point_id = ?
            "#,
            mac,
            id
        )
        .execute(&state.db)
        .await
    } else {
        sqlx::query!(
            r#"
            UPDATE bssids
            SET access_point_id = NULL
            WHERE mac = ? COLLATE NOCASE
              AND access_point_id = ?
            "#,
            mac,
            id
        )
        .execute(&state.db)
        .await
    }
    .map_err(|error| {
        tracing::error!("Failed to delete or unassign BSSID {mac} from access point {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to delete or unassign BSSID")
    })?;

    if result.rows_affected() == 0 {
        return Err(ApiError::new(
            ErrorCode::BssidAssignmentNotFound,
            format!("BSSID '{mac}' is not assigned to access point '{id}'"),
        ));
    }

    Ok(StatusCode::NO_CONTENT)
}
