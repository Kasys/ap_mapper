axum handlers can use this AppState (found in crate::api::state):
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

axum handlers should just return this type (found in crate::api::error):
pub type ApiResult<T> = Result<T, ApiError>;

#[derive(Debug)]
pub struct ApiError {
    pub code: ErrorCode,
    pub detail: String,
    pub errors: Option<Vec<FieldError>>,
}

impl ApiError {
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
            errors: None,
        }
    }

    pub fn with_errors(mut self, errors: Vec<FieldError>) -> Self {
        self.errors = Some(errors);
        self
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

in the axum handler ApiError gets converted into a response via ApiErrorResponse:
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiErrorResponse {
    #[serde(rename = "type")]
    pub error_type: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
    pub code: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<FieldError>>,
}

ErrorCodes are defined with this Macro:
define_error_codes!(
    pub enum ErrorCode {
        InternalServerError => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal server error",
            "Internal server error"),
        FloorNotFound => (
            StatusCode::NOT_FOUND,
            "Floor Not Found",
            "The specified floor does not exist"),
        BssidAlreadyExists => (
            StatusCode::CONFLICT,
            "BSSID Already Exists",
            "A BSSID with the specified MAC address already exists"),
        AccessPointNotFound => (
            StatusCode::NOT_FOUND,
            "Access Point Not Found",
            "The specified access point does not exist"),
    }
);

This makes each error type available under crate::api::error::error_codes for use a an utoipa response, which provides appropriate StatusCode, Description and Body=ApiErrorResponse
Example:
responses(
        (
            status = StatusCode::CREATED,
            description = "Access point created successfully",
            body = AccessPointResponse
        ),
        error_codes::FloorNotFound,
        error_codes::BssidAlreadyExists,
        error_codes::InternalServerError
    )