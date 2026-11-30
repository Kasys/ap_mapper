use axum::{Json, extract::{Path, State}, http::StatusCode};

use crate::api::{
    bssids::types::{Bssid, normalize_mac},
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
                   specified in the path. An existing BSSID assigned to \
                   another access point cannot be reassigned.",
    params(
        ("id" = String, Path, description = "Access point ID"),
        ("bssid" = String, Path, description = "BSSID MAC address")
    ),
    request_body(content = Bssid, description = "BSSID information"),
    responses(
        (status = StatusCode::NO_CONTENT, description = "BSSID successfully assigned"),
        error_codes::InvalidBssidMac,
        error_codes::BssidMacMismatch,
        error_codes::AccessPointNotFound,
        error_codes::BssidAlreadyAssigned,
        error_codes::InternalServerError
    )
)]
pub async fn assign_bssid(
    State(state): State<AppState>,
    Path((id, bssid)): Path<(String, String)>,
    Json(mut payload): Json<Bssid>,
) -> ApiResult<StatusCode> {
    let path_mac = normalize_mac(&bssid).ok_or_else(|| {
        ApiError::new(ErrorCode::InvalidBssidMac, format!("'{bssid}' is not a valid MAC address"))
    })?;
    let body_mac = normalize_mac(&payload.mac).ok_or_else(|| {
        ApiError::new(
            ErrorCode::InvalidBssidMac,
            format!("'{}' is not a valid MAC address", payload.mac),
        )
    })?;

    if path_mac != body_mac {
        return Err(ApiError::new(
            ErrorCode::BssidMacMismatch,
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

    let existing = sqlx::query!(
        "SELECT mac, access_point_id FROM bssids WHERE mac = ? COLLATE NOCASE",
        &path_mac
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to check BSSID {path_mac}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
    })?;

    if let Some(existing) = existing {
        if let Some(assigned_ap_id) = existing.access_point_id.as_deref()
            && assigned_ap_id != id.as_str()
        {
            return Err(ApiError::new(
                ErrorCode::BssidAlreadyAssigned,
                format!("BSSID '{path_mac}' is already assigned to another access point"),
            ));
        }

        sqlx::query!(
            r#"
            UPDATE bssids
            SET ssid = ?, band = ?, frequency = ?, access_point_id = ?
            WHERE mac = ?
            "#,
            payload.ssid,
            payload.band,
            payload.frequency,
            id,
            existing.mac
        )
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!("Failed to update BSSID {path_mac}: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
        })?;
    } else {
        sqlx::query!(
            r#"
            INSERT INTO bssids (mac, ssid, band, frequency, access_point_id)
            VALUES (?, ?, ?, ?, ?)
            "#,
            payload.mac,
            payload.ssid,
            payload.band,
            payload.frequency,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!("Failed to insert BSSID {path_mac}: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
        })?;
    }

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit BSSID assignment: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
    })?;

    Ok(StatusCode::NO_CONTENT)
}
