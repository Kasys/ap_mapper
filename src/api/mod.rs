//! HTTP API routing, request handling, and shared API contracts.

#![allow(dead_code)]
#![allow(unused_variables)]

use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::api::{error::ApiErrorResponse, state::AppState};

/// OpenAPI metadata and shared schemas for the AP Mapper API.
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

/// Builds the API router and mounts all resource routes under the /api prefix.
///
/// The returned router retains the OpenAPI metadata registered by each endpoint.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::with_openapi(ApiDoc::openapi()).nest(
        "/api",
        OpenApiRouter::new()
            .merge(aps::router())
            .merge(floors::router()),
    )
}
