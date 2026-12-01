//! Handler and request type for creating access points.

use std::collections::HashSet;

use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::api::{
    aps::types::AccessPointResponse,
    bssids::{
        service as bssid_service,
        types::{Bssid, normalize_mac},
    },
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    state::AppState,
    types::Position,
};

/// Input used to create an access point and optionally assign BSSIDs.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAccessPointRequest {
    /// Display name of the access point.
    pub name: String,

    /// Optional description of the access point.
    pub description: Option<String>,

    /// ID of an existing floor to assign the access point to.
    pub floor_id: Option<String>,

    /// Position of the access point on the floor plan.
    /// Both coordinates must be provided together.
    pub position: Option<Position>,

    /// BSSIDs to assign to the access point during creation.
    /// Existing BSSIDs are moved to this access point and their metadata is updated.
    pub bssids: Option<Vec<Bssid>>,
}

#[utoipa::path(
    post,
    path = "",
    tag = "Access Points",
    summary = "Create an access point",
    description = "Creates a new access point. The access point ID is \\
                   generated automatically. Optionally, BSSIDs can be \\
                   provided and assigned during creation. Existing BSSIDs are moved \\
                   to the new access point and their metadata is updated.",
    request_body(
        content = CreateAccessPointRequest,
        description = "Access point information"
    ),
    responses(
        (
            status = StatusCode::CREATED,
            description = "Access point created successfully",
            body = AccessPointResponse
        ),
        error_codes::FloorNotFound,
        error_codes::InvalidBssidMac,
        error_codes::BssidAlreadyExists,
        error_codes::InternalServerError
    )
)]
/// Creates an access point and assigns any BSSIDs included in the request.
///
/// All supplied MAC addresses are normalized and checked for duplicates
/// before database changes begin. AP creation and BSSID assignments commit
/// together in one transaction.
///
/// # Errors
///
/// Returns an API error for a missing floor, an invalid or duplicate BSSID
/// MAC address, or a database failure.
pub async fn create_access_point(
    State(state): State<AppState>,
    Json(payload): Json<CreateAccessPointRequest>,
) -> ApiResult<(StatusCode, Json<AccessPointResponse>)> {
    let id = Uuid::new_v4().to_string();

    let mut bssids = payload.bssids.unwrap_or_default();
    let mut seen_macs = HashSet::with_capacity(bssids.len());

    // Validate and normalize the complete list before making database changes.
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

    let mut tx = state.db.begin().await.map_err(|e| {
        tracing::error!("Failed to start database transaction: {e}");

        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to start database transaction",
        )
    })?;

    // Insert access point
    sqlx::query!(
        r#"
        INSERT INTO access_points
            (id, name, description, floor_id, position_x, position_y)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
        &id,
        &payload.name,
        &payload.description,
        &payload.floor_id,
        payload.position.as_ref().map(|p| p.x),
        payload.position.as_ref().map(|p| p.y),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(db_err) = &e
            && db_err.is_foreign_key_violation()
        {
            return ApiError::new(
                ErrorCode::FloorNotFound,
                "The specified floor does not exist",
            );
        }

        tracing::error!("Failed to create access point: {e}");

        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to create access point",
        )
    })?;

    // Assign BSSIDs. Existing records are moved to the new access point.
    for bssid in &bssids {
        bssid_service::assign_bssid(&mut tx, bssid, &id)
            .await
            .map_err(|error| {
                tracing::error!(
                    "Failed to assign BSSID '{}' during AP creation: {error}",
                    bssid.mac
                );
                ApiError::new(ErrorCode::InternalServerError, "Failed to assign BSSID")
            })?;
    }

    tx.commit().await.map_err(|e| {
        tracing::error!("Failed to commit transaction: {e}");
        ApiError::new(
            ErrorCode::InternalServerError,
            "Failed to commit transaction",
        )
    })?;

    let response = AccessPointResponse {
        id,
        name: payload.name,
        description: payload.description,
        floor_id: payload.floor_id,
        position: payload.position,
        bssids,
    };

    Ok((StatusCode::CREATED, Json(response)))
}
