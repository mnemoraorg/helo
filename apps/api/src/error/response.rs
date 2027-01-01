use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use super::AppError;

#[derive(Serialize)]
struct ErrorBody {
    data: serde_json::Value,
    errors: Vec<ErrorDetail>,
}

#[derive(Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: &'static str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::Database(error) => {
                tracing::error!(%error, "database error");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "database_unavailable",
                    "database unavailable",
                )
            }
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized", "unauthorized"),
            Self::ServiceUnavailable(message) => {
                tracing::warn!(%message, "service unavailable");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "service_unavailable",
                    "service unavailable",
                )
            }
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found", "not found"),
            Self::BadRequest => (StatusCode::BAD_REQUEST, "bad_request", "bad request"),
            Self::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "method not allowed",
            ),
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_server_error",
                "internal server error",
            ),
        };

        (
            status,
            Json(ErrorBody {
                data: serde_json::Value::Null,
                errors: vec![ErrorDetail { code, message }],
            }),
        )
            .into_response()
    }
}
