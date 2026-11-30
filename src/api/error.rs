use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use heck::{ToKebabCase, ToShoutySnakeCase};
use serde::Serialize;
use utoipa::ToSchema;

pub type ApiResult<T> = Result<T, ApiError>;

macro_rules! define_error_codes {
    (
        $vis:vis enum $name:ident {
            $(
                $variant:ident => ($status:expr, $title:literal, $description:literal)
            ),+ $(,)?
        }
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis enum $name {
            $(
                $variant,
            )+
        }

        impl $name {
            pub const fn status_code(self) -> axum::http::StatusCode {
                match self {
                    $(
                        Self::$variant => $status,
                    )+
                }
            }

            pub const fn title(self) -> &'static str {
                match self {
                    $(
                        Self::$variant => $title,
                    )+
                }
            }

            pub const fn description(self) -> &'static str {
                match self {
                    $(
                        Self::$variant => $description,
                    )+
                }
            }
        }

        $vis mod error_codes {
            $(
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
                                "application/json",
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
        BssidAlreadyExists => (
            StatusCode::CONFLICT,
            "BSSID Already Exists",
            "A BSSID with the specified MAC address already exists"),
        InvalidBssidMac => (
            StatusCode::BAD_REQUEST,
            "Invalid BSSID MAC Address",
            "The specified BSSID is not a valid colon-separated MAC address"),
        BssidMacMismatch => (
            StatusCode::BAD_REQUEST,
            "BSSID MAC Address Mismatch",
            "The BSSID MAC address in the request body must match the path parameter"),
        BssidAlreadyAssigned => (
            StatusCode::CONFLICT,
            "BSSID Already Assigned",
            "The BSSID is already assigned to another access point"),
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
    pub fn slug(self) -> String {
        self.code().to_kebab_case()
    }

    pub fn code(self) -> String {
        format!("{self:?}").to_shouty_snake_case()
    }

    pub fn error_type(self) -> String {
        format!("https://api.example.com/errors/{}", self.slug())
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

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
