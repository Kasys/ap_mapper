use axum::{Json, extract::Path, http::StatusCode};

use crate::api::bssids::types::Bssid;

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
        (
            status = 200,
            description = "BSSID successfully retrieved",
            body = Bssid
        ),
        (
            status = 404,
            description = "Access point or BSSID assignment not found"
        )
    )
)]
pub async fn get_bssid(
    Path((id, bssid)): Path<(String, String)>,
) -> Result<Json<Bssid>, StatusCode> {
    todo!()
}
