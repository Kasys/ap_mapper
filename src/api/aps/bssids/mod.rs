//! Routes for BSSID operations scoped to an access point.
use utoipa_axum::{router::OpenApiRouter, routes};
use crate::api::state::AppState;

mod assign;
mod delete;
mod get;

/// Builds the nested BSSID routes for an access point.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest(
        "/bssids",
        OpenApiRouter::new()
            .routes(routes!(get::get_bssid))
            .routes(routes!(assign::assign_bssid))
            .routes(routes!(delete::delete_bssid)),
    )
}
