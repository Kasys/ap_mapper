//! Handler for retrieving a BSSID assigned to an access point.

use axum::{Json, extract::{Path, State}};

use crate::api::{
    bssids::types::{Bssid, normalize_mac},
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/{bssid}",
    tag = "Access Points",
    summary = "Get an assigned BSSID",
    description = "Retrieves a BSSID assigned to an access point.",
    params(
        ("id" = String, Path, description = "Access point ID"),
        ("bssid" = String, Path, description = "BSSID MAC address")
    ),
    responses(
        (status = 200, description = "BSSID successfully retrieved", body = Bssid),
        error_codes::InvalidBssidMac,
        error_codes::BssidAssignmentNotFound,
        error_codes::InternalServerError
    )
)]
/// Retrieves a BSSID only when it is assigned to the specified access point.
///
/// The path MAC address is validated and normalized before querying.
///
/// # Errors
///
/// Returns an API error for an invalid MAC address, a missing assignment,
/// or a database failure.
pub async fn get_bssid(
    State(state): State<AppState>,
    Path((id, bssid)): Path<(String, String)>,
) -> ApiResult<Json<Bssid>> {
    let mac = normalize_mac(&bssid).ok_or_else(|| {
        ApiError::new(ErrorCode::InvalidBssidMac, format!("'{bssid}' is not a valid MAC address"))
    })?;

    let result = sqlx::query_as!(
        Bssid,
        r#"
        SELECT mac, ssid, band, frequency AS "frequency: u32"
        FROM bssids
        WHERE mac = ? COLLATE NOCASE
          AND access_point_id = ?
        "#,
        mac,
        id
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Failed to retrieve BSSID {mac} for access point {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to retrieve BSSID")
    })?;

    result.map(Json).ok_or_else(|| {
        ApiError::new(
            ErrorCode::BssidAssignmentNotFound,
            format!("BSSID '{mac}' is not assigned to access point '{id}'"),
        )
    })
}
