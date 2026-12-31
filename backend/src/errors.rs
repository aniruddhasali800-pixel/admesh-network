use crate::modules::publishers::PublisherError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiErrorBody {
    pub error: ApiErrorDetail,
}

#[derive(Debug, Serialize)]
pub struct ApiErrorDetail {
    pub code: &'static str,
    pub message: String,
    pub request_id: Option<String>,
}

pub fn error_response(
    status: StatusCode,
    code: &'static str,
    message: impl Into<String>,
) -> Response {
    (
        status,
        Json(ApiErrorBody {
            error: ApiErrorDetail {
                code,
                message: message.into(),
                request_id: None,
            },
        }),
    )
        .into_response()
}

pub async fn not_implemented() -> Response {
    error_response(
        StatusCode::NOT_IMPLEMENTED,
        "not_implemented",
        "This endpoint is scaffolded and not implemented yet.",
    )
}

impl IntoResponse for PublisherError {
    fn into_response(self) -> Response {
        match self {
            PublisherError::Validation(msg) => {
                error_response(StatusCode::BAD_REQUEST, "validation_error", msg)
            }
            PublisherError::Conflict(msg) => error_response(StatusCode::CONFLICT, "conflict", msg),
            PublisherError::NotFound(msg) => {
                error_response(StatusCode::NOT_FOUND, "not_found", msg)
            }
            PublisherError::Forbidden(msg) => {
                error_response(StatusCode::FORBIDDEN, "forbidden", msg)
            }
            PublisherError::ChallengeExpired(msg) => {
                error_response(StatusCode::GONE, "challenge_expired", msg)
            }
            PublisherError::Internal(err) => {
                tracing::error!(error = %err, "internal publisher error");
                error_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "An internal server error occurred.",
                )
            }
        }
    }
}
