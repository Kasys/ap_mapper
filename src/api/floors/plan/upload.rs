//! Handler for uploading or replacing a floor-plan image.

use axum::{
    body::to_bytes,
    extract::{Path, Request, State},
    http::{header::CONTENT_TYPE, StatusCode},
};
use std::path::PathBuf;

use crate::api::{
    error::{ApiError, ApiResult, ErrorCode, error_codes},
    floors::plan::storage::{
        extension_for_mime, file_path_for_url, remove_staged_file, stage_file,
        FLOOR_PLAN_URL_PREFIX,
    },
    state::AppState,
};

/// Maximum accepted floor-plan upload size (100 MiB).
const MAX_UPLOAD_SIZE: usize = 100 * 1024 * 1024;

#[utoipa::path(
    put,
    path = "",
    tag = "Floors",
    summary = "Upload floor plan",
    description = "Uploads or replaces the floor plan image for a floor. The request body is raw image data and may not exceed 100 MiB.",
    params(
        ("id" = String, Path, description = "Unique identifier of the floor")
    ),
    request_body(
        content = Vec<u8>,
        content_type = "image/*",
        description = "Raw floor-plan image binary data"
    ),
    responses(
        (status = StatusCode::NO_CONTENT, description = "Floor plan successfully uploaded"),
        error_codes::FloorNotFound,
        error_codes::UnsupportedMediaType,
        error_codes::PayloadTooLarge,
        error_codes::InternalServerError
    )
)]
/// Stores the supplied image as the floor's floor plan, replacing any previous image.
///
/// The client-supplied media type determines the stored extension. The image bytes
/// themselves are not decoded or validated.
pub async fn upload_floor_plan(
    State(state): State<AppState>,
    Path(id): Path<String>,
    request: Request,
) -> ApiResult<StatusCode> {
    let mut tx = state.db.begin().await.map_err(|error| {
        tracing::error!("Failed to begin floor-plan upload transaction for floor {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to upload floor plan")
    })?;

    let floor = sqlx::query!(
        "SELECT floor_plan_url FROM floors WHERE id = ?",
        &id
    )
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to load floor {id} for floor-plan upload: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to upload floor plan")
    })?;

    let Some(floor) = floor else {
        return Err(ApiError::new(
            ErrorCode::FloorNotFound,
            format!("Floor with ID '{id}' does not exist"),
        ));
    };

    let media_type = request
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<mime::Mime>().ok())
        .filter(|media_type| media_type.type_() == mime::IMAGE)
        .ok_or_else(|| {
            ApiError::new(
                ErrorCode::UnsupportedMediaType,
                "The floor plan must use an image media type",
            )
        })?;

    let extension = extension_for_mime(&media_type);
    if extension.is_empty() {
        return Err(ApiError::new(
            ErrorCode::UnsupportedMediaType,
            "The image media type does not have a usable file extension",
        ));
    }

    let bytes = to_bytes(request.into_body(), MAX_UPLOAD_SIZE)
        .await
        .map_err(|_| {
            ApiError::new(
                ErrorCode::PayloadTooLarge,
                "The floor-plan image must not exceed 100 MiB",
            )
        })?;

    tokio::fs::create_dir_all(&state.floor_plan_dir)
        .await
        .map_err(|error| {
            tracing::error!("Failed to create floor-plan storage directory: {error}");
            ApiError::new(ErrorCode::InternalServerError, "Failed to upload floor plan")
        })?;

    let filename = format!("{}.{}", uuid::Uuid::new_v4(), extension);
    let new_file_path: PathBuf = state.floor_plan_dir.join(&filename);
    let new_file_guard = std::mem::DropGuard::new(new_file_path.clone(), |path: PathBuf| {
        if let Err(error) = std::fs::remove_file(&path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::error!("Failed to remove uncommitted floor-plan file {}: {error}", path.display());
            }
        }
    });

    tokio::fs::write(&new_file_path, bytes).await.map_err(|error| {
        tracing::error!("Failed to write floor-plan image {}: {error}", new_file_path.display());
        ApiError::new(ErrorCode::InternalServerError, "Failed to upload floor plan")
    })?;

    let mut staged_old_path = None;
    let mut old_file_guard = None;

    if let Some(old_url) = floor.floor_plan_url.as_deref() {
        if let Some(old_path) = file_path_for_url(&state.floor_plan_dir, old_url) {
            let staged = stage_file(&old_path).map_err(|error| {
                tracing::error!("Failed to stage previous floor-plan file {}: {error}", old_path.display());
                ApiError::new(ErrorCode::InternalServerError, "Failed to upload floor plan")
            })?;

            if let Some((staged_path, restore)) = staged {
                staged_old_path = Some(staged_path);
                old_file_guard = Some(std::mem::DropGuard::new(old_path, restore));
            }
        }
    }

    let public_url = format!("{FLOOR_PLAN_URL_PREFIX}{filename}");
    sqlx::query!(
        "UPDATE floors SET floor_plan_url = ? WHERE id = ?",
        public_url,
        &id
    )
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!("Failed to update floor-plan URL for floor {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to upload floor plan")
    })?;

    tx.commit().await.map_err(|error| {
        tracing::error!("Failed to commit floor-plan upload for floor {id}: {error}");
        ApiError::new(ErrorCode::InternalServerError, "Failed to upload floor plan")
    })?;

    let _ = std::mem::DropGuard::dismiss(new_file_guard);
    if let Some(guard) = old_file_guard {
        let _ = std::mem::DropGuard::dismiss(guard);
    }
    if let Some(path) = staged_old_path {
        remove_staged_file(&path);
    }

    Ok(StatusCode::NO_CONTENT)
}
