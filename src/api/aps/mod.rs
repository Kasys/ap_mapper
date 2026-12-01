//! Access-point endpoints and the persistence logic shared by them.

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::api::state::AppState;

mod bssids;
mod create;
mod delete;
mod get;
mod list;
pub(super) mod service;
pub(super) mod types;
mod update;

/// Builds the access-point routes, including nested BSSID assignment routes.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest(
        "/aps",
        OpenApiRouter::new()
            .routes(routes!(list::list_access_points))
            .routes(routes!(create::create_access_point))
            .routes(routes!(get::get_access_point))
            .routes(routes!(update::update_access_point))
            .routes(routes!(delete::delete_access_point))
            .nest("/{id}", bssids::router()),
    )
}
