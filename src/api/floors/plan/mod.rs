//! Binary floor-plan upload, retrieval, and deletion endpoints.

use utoipa_axum::{router::OpenApiRouter, routes};

mod delete;
mod get;
pub(super) mod storage;
mod upload;

/// Builds the floor-plan routes nested beneath a floor resource.
pub fn router<S: Send + Sync + Clone + 'static>() -> OpenApiRouter<S> {
    OpenApiRouter::new().nest(
        "/{id}/plan",
        OpenApiRouter::new()
            .routes(routes!(upload::upload_floor_plan))
            .routes(routes!(get::get_floor_plan))
            .routes(routes!(delete::delete_floor_plan)),
    )
}
