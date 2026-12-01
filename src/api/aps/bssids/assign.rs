//! Handler for assigning a BSSID to an access point.

use axum::{Json, extract::{Path, State}, http::StatusCode};

use crate::api::{
    bssids::{
        service as bssid_service,
        types::{Bssid, normalize_mac},
    },
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    state::AppState,
};

#[utoipa::path(
    put,
    path = "/{bssid}",
    tag = "Access Points",
    summary = "Assign a BSSID",
    description = "Assigns a BSSID to an existing access point. The BSSID \
                   MAC address in the request body must match the BSSID \
                   specified in the path. If the BSSID already exists, its metadata and assignment are updated. This can move the BSSID from another access point.",
    params(
        ("id" = String, Path, description = "Access point ID"),
        ("bssid" = String, Path, description = "BSSID MAC address")
    ),
    request_body(content = Bssid, description = "BSSID information"),
    responses(
        (status = StatusCode::NO_CONTENT, description = "BSSID successfully assigned"),
        error_codes::InvalidBssidMac,
        error_codes::AccessPointNotFound,
        error_codes::InternalServerError
    )
)]
/// Creates or updates the BSSID record and assigns it to the requested AP.
///
/// The normalized MAC address in the path must match the normalized address
/// in the request body. An existing record may be reassigned from another AP.
///
/// # Errors
///
/// Returns an API error for invalid or mismatched MAC addresses, a missing
/// access point, or a database failure.
pub async fn assign_bssid(
    State(state): State<AppState>,
    Path((id, bssid)): Path<(String, String)>,
    Json(mut payload): Json<Bssid>,
) -> ApiResult<StatusCode> {
    let path_mac = normalize_mac(&bssid).ok_or_else(|| {
        ApiError::new(
            ErrorCode::InvalidBssidMac,
            format!("'{bssid}' is not a valid MAC address"),
        )
    })?;
    let body_mac = normalize_mac(&payload.mac).ok_or_else(|| {
        ApiError::new(
            ErrorCode::InvalidBssidMac,
            format!("'{}' is not a valid MAC address", payload.mac),
        )
    })?;

    if path_mac != body_mac {
        return Err(ApiError::new(
            ErrorCode::InvalidBssidMac,
            "The BSSID MAC address in the request body must match the path parameter",
        ));
    }
    payload.mac = path_mac.clone();

    let mut tx = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin BSSID assignment transaction: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
    })?;

    let access_point = sqlx::query!("SELECT id FROM access_points WHERE id = ?", id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!("Failed to check access point {id}: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
        })?;

    if access_point.is_none() {
        return Err(ApiError::new(
            ErrorCode::AccessPointNotFound,
            format!("Access point with ID '{id}' does not exist"),
        ));
    }

    bssid_service::assign_bssid(&mut tx, &payload, &id)
        .await
        .map_err(|error| {
            tracing::error!("Failed to assign BSSID {path_mac} to access point {id}: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
        })?;

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit BSSID assignment: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
    })?;

    Ok(StatusCode::NO_CONTENT)
}
