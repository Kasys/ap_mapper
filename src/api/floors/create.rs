//! Handler and request type for creating floors.

use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::api::{
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    floors::types::FloorResponse,
    state::AppState,
};

/// Input used to create a floor.
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateFloorRequest {
    /// Display name of the floor.
    pub name: String,
    /// Optional description of the floor.
    pub description: Option<String>,
    /// Level value associated with the floor.
    pub level: i32,
}

#[utoipa::path(
    post,
    path = "",
    tag = "Floors",
    summary = "Create a floor",
    description = "Creates a new floor. The floor ID is generated automatically.",
    request_body(
        content = CreateFloorRequest,
        description = "Floor information"
    ),
    responses(
        (
            status = StatusCode::CREATED,
            description = "Floor created successfully",
            body = FloorResponse
        ),
        error_codes::InternalServerError
    )
)]
/// Creates a floor and returns its resource representation.
///
/// # Errors
///
/// Returns an API error if the database operation fails.
pub async fn create_floor(
    State(state): State<AppState>,
    Json(payload): Json<CreateFloorRequest>,
) -> ApiResult<(StatusCode, Json<FloorResponse>)> {
    let id = Uuid::new_v4().to_string();

    sqlx::query!(
        r#"
        INSERT INTO floors (id, name, description, level)
        VALUES (?, ?, ?, ?)
        "#,
        &id,
        &payload.name,
        &payload.description,
        payload.level
    )
    .execute(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Failed to create floor: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to create floor")
    })?;

    Ok((
        StatusCode::CREATED,
        Json(FloorResponse {
            id,
            name: payload.name,
            description: payload.description,
            level: payload.level,
            floor_plan_url: None,
            access_points: Vec::new(),
        }),
    ))
}
