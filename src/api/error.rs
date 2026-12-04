//! Shared API error types, response serialization, and error-code definitions.

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use heck::{ToKebabCase, ToShoutySnakeCase};
use serde::Serialize;
use utoipa::ToSchema;

/// Result type used by API handlers.
pub type ApiResult<T> = Result<T, ApiError>;

/// Defines API error variants and their stable HTTP and response metadata.
///
/// Each variant provides its status code, title, and description. The macro
/// also generates Utoipa response marker types for endpoint documentation.
macro_rules! define_error_codes {
    (
        $vis:vis enum $name:ident {
            $(
                $variant:ident => ($status:expr, $title:literal, $description:literal)
            ),+ $(,)?
        }
    ) => {
        #[doc = "Stable API error identifiers and their HTTP response metadata."]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString)]
        #[strum(serialize_all = "kebab-case")]
        $vis enum $name {
            $(
                #[doc = $description]
                $variant,
            )+
        }

        impl $name {
            /// Returns the HTTP status associated with this error code.
            pub const fn status_code(self) -> axum::http::StatusCode {
                match self {
                    $(
                        Self::$variant => $status,
                    )+
                }
            }

            /// Returns the human-readable title associated with this error code.
            pub const fn title(self) -> &'static str {
                match self {
                    $(
                        Self::$variant => $title,
                    )+
                }
            }

            /// Returns the default description associated with this error code.
            pub const fn description(self) -> &'static str {
                match self {
                    $(
                        Self::$variant => $description,
                    )+
                }
            }
        }

        #[doc = "Utoipa response marker types for the corresponding API error codes."]
        $vis mod error_codes {
            $(
                #[doc = $description]
                pub struct $variant;

                impl utoipa::IntoResponses for $variant {
                    fn responses() -> std::collections::BTreeMap<
                        String,
                        utoipa::openapi::RefOr<utoipa::openapi::response::Response>
                    > {
                        let status = super::$name::$variant.status_code();
                        let description = super::$name::$variant.description();

                        let response = utoipa::openapi::response::ResponseBuilder::new()
                            .description(description)
                            .content(
                                "application/problem+json",
                                utoipa::openapi::content::ContentBuilder::new()
                                    .schema(Some(utoipa::schema!(crate::api::error::ApiErrorResponse)))
                                    .build(),
                            )
                            .build();

                        let mut responses = std::collections::BTreeMap::new();
                        responses.insert(
                            status.as_u16().to_string(),
                            response.into(),
                        );

                        responses
                    }
                }
            )+
        }
    };
}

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
        FloorPlanNotFound => (
            StatusCode::NOT_FOUND,
            "Floor Plan Not Found",
            "The specified floor plan does not exist"),
        UnsupportedMediaType => (
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Unsupported Media Type",
            "The request content type must be an image media type"),
        PayloadTooLarge => (
            StatusCode::PAYLOAD_TOO_LARGE,
            "Payload Too Large",
            "The uploaded floor-plan image exceeds the maximum allowed size"),
        InvalidFloorDeletionOptions => (
            StatusCode::BAD_REQUEST,
            "Invalid Floor Deletion Options",
            "Deleting BSSIDs requires deleting their associated access points"),
        BssidAlreadyExists => (
            StatusCode::CONFLICT,
            "BSSID Already Exists",
            "The request contains more than one BSSID with the same MAC address"),
        InvalidBssidMac => (
            StatusCode::BAD_REQUEST,
            "Invalid BSSID MAC Address",
            "The BSSID MAC address is invalid or does not match the path parameter"),
        BssidAssignmentNotFound => (
            StatusCode::NOT_FOUND,
            "BSSID Assignment Not Found",
            "The specified access point or BSSID assignment does not exist"),
        AccessPointNotFound => (
            StatusCode::NOT_FOUND,
            "Access Point Not Found",
            "The specified access point does not exist"),
    }
);

impl ErrorCode {
    /// Returns the kebab-case identifier used in the error type URI.
    pub fn slug(self) -> String {
        self.code().to_kebab_case()
    }

    /// Returns the stable uppercase identifier serialized in API responses.
    pub fn code(self) -> String {
        format!("{self:?}").to_shouty_snake_case()
    }

    /// Returns the URI identifying this error category.
    pub fn error_type(self) -> String {
        format!("/errors/{}", self.slug())
    }
}

/// Public description of a stable API error category.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorDescription {
    /// Relative URI identifying the error category.
    #[serde(rename = "type")]
    pub error_type: String,
    /// Human-readable error title.
    pub title: String,
    /// HTTP status normally returned for this error category.
    pub status: u16,
    /// Stable machine-readable error identifier.
    pub code: String,
    /// General explanation of the error category.
    pub description: String,
}

impl From<ErrorCode> for ErrorDescription {
    fn from(code: ErrorCode) -> Self {
        Self {
            error_type: code.error_type(),
            title: code.title().to_string(),
            status: code.status_code().as_u16(),
            code: code.code(),
            description: code.description().to_string(),
        }
    }
}

/// Identifies a validation problem with a specific request field.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FieldError {
    /// Name of the invalid request field.
    pub field: String,
    /// Explanation of the validation failure.
    pub message: String,
}

/// Problem-details response body returned for API errors.
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiErrorResponse {
    /// URI identifying the error category.
    #[serde(rename = "type")]
    pub error_type: String,
    /// Short human-readable error title.
    pub title: String,
    /// HTTP status code.
    pub status: u16,
    /// Request-specific explanation of the failure.
    pub detail: String,
    /// Stable machine-readable error identifier.
    pub code: String,

    /// Optional field-level validation errors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<FieldError>>,
}

impl From<ApiError> for ApiErrorResponse {
    fn from(error: ApiError) -> Self {
        Self {
            error_type: error.code.error_type(),
            title: error.code.title().to_string(),
            status: error.code.status_code().as_u16(),
            detail: error.detail,
            code: error.code.code(),
            errors: error.errors,
        }
    }
}

/// Internal error returned by API handlers and converted into an HTTP response.
#[derive(Debug)]
pub struct ApiError {
    /// Category determining the HTTP status and stable response metadata.
    pub code: ErrorCode,
    /// Request-specific detail included in the response.
    pub detail: String,
    /// Optional field-level validation details.
    pub errors: Option<Vec<FieldError>>,
}

impl ApiError {
    /// Creates an API error with the supplied category and detail.
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
            errors: None,
        }
    }

    /// Attaches field-level validation errors to this API error.
    pub fn with_errors(mut self, errors: Vec<FieldError>) -> Self {
        self.errors = Some(errors);
        self
    }

    /// Builds the serializable response body without consuming the error.
    pub fn response(&self) -> ApiErrorResponse {
        ApiErrorResponse {
            error_type: self.code.error_type(),
            title: self.code.title().to_string(),
            status: self.code.status_code().as_u16(),
            detail: self.detail.clone(),
            code: self.code.code(),
            errors: self.errors.clone(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.code.status_code();
        let response = ApiErrorResponse::from(self);

        (
            status,
            [(axum::http::header::CONTENT_TYPE, "application/problem+json")],
            Json(response),
        )
            .into_response()
    }
}
