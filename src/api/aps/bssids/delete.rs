use axum::{extract::Path, http::StatusCode};

#[utoipa::path(
    delete,
    path = "/{bssid}",
    tag = "Access Points",
    summary = "Unassign a BSSID",
    description = "Removes a BSSID assignment from an access point.",
    params(
        ("id" = String, Path, description = "Access point ID"),
        ("bssid" = String, Path, description = "BSSID MAC address")
    ),
    responses(
        (
            status = 204,
            description = "BSSID successfully unassigned"
        ),
        (
            status = 404,
            description = "Access point or BSSID assignment not found"
        )
    )
)]
pub async fn delete_bssid(
    Path((id, bssid)): Path<(String, String)>,
) -> Result<StatusCode, StatusCode> {
    todo!()
}
