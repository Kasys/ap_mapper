//! HTTP API routing, request handling, and shared API contracts.

#![allow(dead_code)]
#![allow(unused_variables)]

use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::{
    api::{
        error::{ApiErrorResponse, ErrorDescription},
        state::AppState,
    },
    scan::{AdapterInfo, BssidObservation, ScanError, ScanEvent, ScanResult},
};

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
        ),
        (
            name = "Scanning",
            description = "Live Wi-Fi discovery and scan observations."
        ),
        (
            name = "Errors",
            description = "Descriptions of stable API error categories."
        )
    ),
    components(schemas(
        ApiErrorResponse,
        ErrorDescription,
        ScanResult,
        AdapterInfo,
        BssidObservation,
        ScanError,
        ScanEvent
    ))
)]
pub struct ApiDoc;

mod aps;
mod bssids;
pub mod error;
mod errors;
mod floors;
mod scan;
pub mod state;
mod types;

/// Builds the API router with resource routes under `/api` and error descriptions under `/errors`.
///
/// The returned OpenAPI router retains metadata registered by each endpoint.
/// Application-level services such as the frontend and Swagger UI are composed
/// separately by `crate::app`.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(errors::router())
        .nest(
            "/api",
            OpenApiRouter::new()
                .merge(aps::router())
                .merge(floors::router())
                .merge(scan::router()),
        )
}
