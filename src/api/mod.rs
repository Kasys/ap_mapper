//! HTTP API routing, request handling, and shared API contracts.

#![allow(dead_code)]
#![allow(unused_variables)]

use axum::{http::Request, Router};
use tower_http::{
    services::ServeDir,
    trace::{DefaultOnFailure, DefaultOnResponse, TraceLayer},
};
use tracing::Level;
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

/// Builds the complete application router, including the public floor-plan file service.
///
/// The static service is mounted outside the `/api` prefix. The returned OpenAPI
/// document describes only the API routes.
pub fn app_router(state: AppState) -> (Router, utoipa::openapi::OpenApi) {
    let floor_plan_dir = state.floor_plan_dir.clone();
    let (router, openapi) = router().with_state(state).split_for_parts();

    let app = router
        .nest_service("/floorplans", ServeDir::new(floor_plan_dir))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request<_>| {
                    tracing::info_span!(
                        "http_request",
                        method = %request.method(),
                        path = request.uri().path(),
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO))
                .on_failure(DefaultOnFailure::new().level(Level::WARN)),
        );

    (app, openapi)
}
