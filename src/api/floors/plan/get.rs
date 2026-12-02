//! Handler for retrieving a floor-plan image.

use axum::{
    body::Body,
    extract::{Path, State},
    http::{header::CONTENT_TYPE, HeaderValue, StatusCode},
    response::Response,
};

use crate::api::{
    error::{ApiError, ApiErrorResponse, ApiResult, ErrorCode, error_codes},
    floors::plan::storage::file_path_for_url,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "",
    tag = "Floors",
    summary = "Get floor plan",
    description = "Retrieves the floor plan image for a floor. The response content type is inferred from the stored file extension.",
    params(
        ("id" = String, Path, description = "Unique identifier of the floor")
    ),
    responses(
        (status = StatusCode::OK, description = "Floor plan image successfully retrieved",
            content_type = "image/*",
            body = [u8]
        ),
        (status = StatusCode::NOT_FOUND, description = "The specified floor or floor plan does not exist", body = ApiErrorResponse),
        error_codes::InternalServerError
    )
)]
/// Returns the binary floor-plan image associated with the requested floor.
///
/// The response content type is inferred from the stored file extension.
pub async fn get_floor_plan(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Response> {
    let floor = sqlx::query!(
        "SELECT floor_plan_url FROM floors WHERE id = ?",
        &id
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Failed to load floor {id} for floor-plan retrieval: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to retrieve floor plan")
    })?;

    let Some(floor) = floor else {
        return Err(ApiError::new(
            ErrorCode::FloorNotFound,
            format!("Floor with ID '{id}' does not exist"),
        ));
    };

    let Some(url) = floor.floor_plan_url else {
        return Err(ApiError::new(
            ErrorCode::FloorPlanNotFound,
            format!("Floor '{id}' does not have a floor plan"),
        ));
    };

    let Some(path) = file_path_for_url(&state.floor_plan_dir, &url) else {
        return Err(ApiError::new(
            ErrorCode::FloorPlanNotFound,
            format!("Floor plan for floor '{id}' was not found"),
        ));
    };

    let bytes = tokio::fs::read(&path).await.map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            ApiError::new(
                ErrorCode::FloorPlanNotFound,
                format!("Floor plan for floor '{id}' was not found"),
            )
        } else {
            tracing::error!("Failed to read floor-plan file {}: {error}", path.display());
            ApiError::new(ErrorCode::InternalServerError, "Failed to retrieve floor plan")
        }
    })?;

    let guessed_media_type = mime_guess::from_path(&path).first_or_octet_stream();
    let media_type = if guessed_media_type == mime::APPLICATION_OCTET_STREAM {
        let extension = path.extension().and_then(|value| value.to_str()).unwrap_or("octet-stream");
        format!("image/{extension}")
    } else {
        guessed_media_type.to_string()
    };
    let content_type = HeaderValue::from_str(&media_type).map_err(|error| {
        tracing::error!("Failed to construct floor-plan content type: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to retrieve floor plan")
    })?;

    let mut response = Response::new(Body::from(bytes));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(CONTENT_TYPE, content_type);
    Ok(response)
}
