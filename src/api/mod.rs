#![allow(dead_code)]
#![allow(unused_variables)]

use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::api::{error::ApiErrorResponse, state::AppState};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "AP Mapper API",
        version = "1.0.0",
        description = "API for managing wireless access points, BSSIDs and floor plans."
    ),
    tags(
        (
            name = "Access Points",
            description = "Operations for managing wireless access points."
        ),
        (
            name = "Floors",
            description = "Operations for managing floors and their associated access points."
        )
    ),
    components(schemas(ApiErrorResponse))
)]
pub struct ApiDoc;

mod aps;
mod bssids;
pub mod error;
mod floors;
pub mod state;
mod types;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::with_openapi(ApiDoc::openapi()).nest(
        "/api",
        OpenApiRouter::new()
            .merge(aps::router())
            .merge(floors::router()),
    )
}
