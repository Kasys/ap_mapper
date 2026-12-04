//! Public descriptions for stable API error categories.

use axum::{
    Json,
    extract::Path,
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::api::{
    error::{ErrorCode, ErrorDescription},
    state::AppState,
};

/// Builds the public error-description routes outside the `/api` prefix.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().nest(
        "/errors",
        OpenApiRouter::new().routes(routes!(get_error_description)),
    )
}

#[utoipa::path(
    get,
    path = "/{code}",
    tag = "Errors",
    summary = "Get an API error description",
    description = "Returns the stable title, HTTP status, identifier, and description for an API error category. The path segment uses the kebab-case error identifier.",
    params(
        ("code" = String, Path, description = "Kebab-case API error identifier, such as floor-not-found")
    ),
    responses(
        (
            status = StatusCode::OK,
            description = "Description of the requested API error category",
            body = ErrorDescription
        ),
        (
            status = StatusCode::NOT_FOUND,
            description = "No API error category exists with the supplied identifier",
            body = ErrorDescription
        )
    )
)]
/// Returns the public description associated with a stable API error identifier.
///
/// Unknown identifiers return a JSON description with HTTP status 404.
pub async fn get_error_description(Path(code): Path<String>) -> impl IntoResponse {
    match code.parse::<ErrorCode>() {
        Ok(error_code) => {
            (StatusCode::OK, Json(ErrorDescription::from(error_code))).into_response()
        }
        Err(_) => (
            StatusCode::NOT_FOUND,
            Json(ErrorDescription {
                error_type: format!("/errors/{code}"),
                title: "Error Not Found".to_string(),
                status: StatusCode::NOT_FOUND.as_u16(),
                code: "ERROR_NOT_FOUND".to_string(),
                description: format!(
                    "No API error category is registered with the identifier '{code}'."
                ),
            }),
        )
            .into_response(),
    }
}
