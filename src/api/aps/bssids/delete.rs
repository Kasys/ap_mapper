use axum::{extract::{Path, State}, http::StatusCode};

use crate::api::{
    bssids::types::normalize_mac,
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    state::AppState,
};

#[utoipa::path(
    delete,
    path = "/{bssid}",
    tag = "Access Points",
    summary = "Unassign a BSSID",
    description = "Removes a BSSID assignment from an access point. The BSSID record is preserved.",
    params(
        ("id" = String, Path, description = "Access point ID"),
        ("bssid" = String, Path, description = "BSSID MAC address")
    ),
    responses(
        (status = StatusCode::NO_CONTENT, description = "BSSID successfully unassigned"),
        error_codes::InvalidBssidMac,
        error_codes::BssidAssignmentNotFound,
        error_codes::InternalServerError
    )
)]
pub async fn delete_bssid(
    State(state): State<AppState>,
    Path((id, bssid)): Path<(String, String)>,
) -> ApiResult<StatusCode> {
    let mac = normalize_mac(&bssid).ok_or_else(|| {
        ApiError::new(ErrorCode::InvalidBssidMac, format!("'{bssid}' is not a valid MAC address"))
    })?;

    let result = sqlx::query!(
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
    .map_err(|error| {
        tracing::error!("Failed to unassign BSSID {mac} from access point {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to unassign BSSID")
    })?;

    if result.rows_affected() == 0 {
        return Err(ApiError::new(
            ErrorCode::BssidAssignmentNotFound,
            format!("BSSID '{mac}' is not assigned to access point '{id}'"),
        ));
    }

    Ok(StatusCode::NO_CONTENT)
}
