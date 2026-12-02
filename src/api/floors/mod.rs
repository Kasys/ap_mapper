//! Floor resource endpoints and their response types.

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::api::state::AppState;

mod create;
mod delete;
mod get;
mod list;
mod plan;
mod service;
pub(super) mod types;
mod update;

/// Builds the floor routes and nests the binary floor-plan resource routes.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest(
        "/floors",
        OpenApiRouter::new()
            .routes(routes!(create::create_floor))
            .routes(routes!(delete::delete_floor))
            .routes(routes!(get::get_floor))
            .routes(routes!(list::list_floors))
            .routes(routes!(update::update_floor))
            .merge(plan::router()),
    )
}
