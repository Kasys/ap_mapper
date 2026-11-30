use axum::{Json, extract::Path, http::StatusCode};

use crate::api::bssids::types::Bssid;

#[utoipa::path(
    put,
    path = "/{bssid}",
    tag = "Access Points",
    summary = "Assign a BSSID",
    description = "Assigns a BSSID to an existing access point. The BSSID \
                   MAC address in the request body must match the BSSID \
                   specified in the path.",
    params(
        ("id" = String, Path, description = "Access point ID"),
        ("bssid" = String, Path, description = "BSSID MAC address")
    ),
    request_body(
        content = Bssid,
        description = "BSSID information"
    ),
    responses(
        (
            status = 204,
            description = "BSSID successfully assigned"
        ),
        (
            status = 404,
            description = "Access point not found"
        ),
        (
            status = 409,
            description = "BSSID already assigned to another access point"
        )
    )
)]
pub async fn assign_bssid(
    Path((id, bssid)): Path<(String, String)>,
    Json(payload): Json<Bssid>,
) -> Result<StatusCode, StatusCode> {
    todo!()
}
