//! Handler and request type for partially updating access points.

use std::collections::HashSet;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_with::rust::double_option;
use utoipa::ToSchema;

use crate::api::{
    aps::{service, types::AccessPointResponse},
    bssids::{
        service as bssid_service,
        types::{Bssid, normalize_mac},
    },
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    state::AppState,
    types::Position,
};

/// Fields that may be changed on an existing access point.
#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateAccessPointRequest {
    /// New access point name.
    pub name: Option<String>,

    /// New description. Set to null to clear the description.
    #[serde(default, with = "double_option")]
    pub description: Option<Option<String>>,

    /// New floor ID. Set to null to remove the floor assignment.
    #[serde(default, with = "double_option")]
    pub floor_id: Option<Option<String>>,

    /// New position. Set to null to remove the position.
    #[serde(default, with = "double_option")]
    pub position: Option<Option<Position>>,

    /// Replacement list of BSSIDs. An empty list removes all assignments.
    pub bssids: Option<Vec<Bssid>>,
}

#[utoipa::path(
    patch,
    path = "/{id}",
    tag = "Access Points",
    summary = "Update an access point",
    description = "Updates an existing access point. Only the fields \
                   provided in the request are modified. Nullable fields \
                   set to null are cleared. The access point ID cannot \
                   be changed.",
    params(
        ("id" = String, Path, description = "Access point ID")
    ),
    request_body(
        content = UpdateAccessPointRequest,
        description = "Fields to update"
    ),
    responses(
        (
            status = StatusCode::OK,
            description = "Access point updated successfully",
            body = AccessPointResponse
        ),
        error_codes::AccessPointNotFound,
        error_codes::FloorNotFound,
        error_codes::InvalidBssidMac,
        error_codes::BssidAlreadyExists,
        error_codes::InternalServerError
    )
)]
/// Applies the requested changes and returns the complete updated access point.
///
/// The supplied BSSID list replaces the current assignments. MAC addresses
/// are normalized and checked for duplicates before the transaction begins.
/// Resource updates, assignment replacement, and response retrieval share
/// one transaction so the update is atomic.
///
/// # Errors
///
/// Returns an API error if the AP or referenced floor does not exist, a BSSID
/// MAC is invalid or duplicated, or a database operation fails.
pub async fn update_access_point(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateAccessPointRequest>,
) -> ApiResult<(StatusCode, Json<AccessPointResponse>)> {
    let bssids = if let Some(mut bssids) = payload.bssids {
        let mut seen_macs = HashSet::with_capacity(bssids.len());

        // Validate and normalize the complete replacement list before
        // changing the access point or its current BSSID assignments.
        for bssid in &mut bssids {
            bssid.mac = normalize_mac(&bssid.mac).ok_or_else(|| {
                ApiError::new(
                    ErrorCode::InvalidBssidMac,
                    format!("'{}' is not a valid MAC address", bssid.mac),
                )
            })?;

            if !seen_macs.insert(bssid.mac.clone()) {
                return Err(ApiError::new(
                    ErrorCode::BssidAlreadyExists,
                    format!(
                    "BSSID '{}' occurs more than once in the request",
                    bssid.mac
                ),
                ));
            }
        }

        Some(bssids)
    } else {
        None
    };

    let mut tx = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin access point update transaction: {error}");
        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to update access point",
        )
    })?;

    let result = sqlx::query!(
        r#"
        UPDATE access_points
        SET
            name = COALESCE(?, name),
            description = CASE
                WHEN ? THEN ?
                ELSE description
            END,
            floor_id = CASE
                WHEN ? THEN ?
                ELSE floor_id
            END,
            position_x = CASE
                WHEN ? THEN ?
                ELSE position_x
            END,
            position_y = CASE
                WHEN ? THEN ?
                ELSE position_y
            END
        WHERE id = ?
        "#,
        payload.name,
        payload.description.is_some(),
        payload.description,
        payload.floor_id.is_some(),
        payload.floor_id,
        payload.position.is_some(),
        payload.position.flatten().map(|position| position.x),
        payload.position.is_some(),
        payload.position.flatten().map(|position| position.y),
        id
    )
    .execute(&mut *tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(db_error) if db_error.is_foreign_key_violation() => ApiError::new(
            ErrorCode::FloorNotFound,
            "The specified floor does not exist",
        ),
        _ => {
            tracing::error!("Failed to update access point {id}: {error}");
            ApiError::new(
                ErrorCode::InternalServerError,
                "Failed to update access point",
            )
        }
    })?;

    if result.rows_affected() == 0 {
        return Err(ApiError::new(
            ErrorCode::AccessPointNotFound,
            format!("Access point {id} does not exist"),
        ));
    }

    // Replace BSSID assignments if the field was provided.
    if let Some(bssids) = bssids {
        // Remove the current assignments.
        sqlx::query!(
            r#"
            UPDATE bssids
            SET access_point_id = NULL
            WHERE access_point_id = ?
            "#,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!("Failed to remove BSSID assignments for {id}: {error}");
            ApiError::new(
                ErrorCode::InternalServerError,
                "Failed to update BSSID assignments",
            )
        })?;

        // Insert or update the supplied BSSIDs.
        for bssid in &bssids {
            bssid_service::assign_bssid(&mut tx, bssid, &id)
                .await
                .map_err(|error| {
                    tracing::error!(
                        "Failed to assign BSSID {} to access point {id}: {error}",
                        bssid.mac
                    );
                    ApiError::new(ErrorCode::InternalServerError, "Failed to update BSSID")
                })?;
        }
    }

    let access_point = service::get_access_point(&mut tx, &id)
        .await
        .map_err(|error| {
            tracing::error!("Failed to retrieve updated access point {id}: {error}");

            ApiError::new(
                ErrorCode::InternalServerError,
                "Failed to retrieve access point",
            )
        })?
        .ok_or_else(|| {
            ApiError::new(
                ErrorCode::AccessPointNotFound,
                format!("Access point {id} does not exist"),
            )
        })?;

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit access point update transaction: {error}");
        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to update access point",
        )
    })?;

    Ok((StatusCode::OK, Json(access_point)))
}
