//! Standardized API error handling following RFC 7807 Problem Details.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

/// RFC 7807 Problem Details structure.
#[derive(Debug, Serialize)]
pub struct ProblemDetails {
    pub r#type: &'static str,
    pub title: &'static str,
    pub status: u16,
    pub detail: String,
    pub instance: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Authentication required: {0}")]
    Unauthorized(String),

    #[error("Access forbidden")]
    Forbidden,

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Database error: {0}")]
    Database(#[from] crate::db::DbError),

    #[error("Internal server error")]
    Internal,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, title, detail) = match self {
            Self::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, "Unauthorized", msg),
            Self::Forbidden => (
                StatusCode::FORBIDDEN,
                "Forbidden",
                "You do not have permission to access this resource.".to_string(),
            ),
            Self::Validation(msg) => (StatusCode::UNPROCESSABLE_ENTITY, "Validation Error", msg),
            Self::NotFound(msg) => (StatusCode::NOT_FOUND, "Not Found", msg),
            Self::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database Error",
                "A database error occurred while processing the request.".to_string(),
            ),
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "An unexpected internal error occurred.".to_string(),
            ),
        };

        let problem = ProblemDetails {
            r#type: "https://hackforge.dev/errors/problem",
            title,
            status: status.as_u16(),
            detail,
            instance: "/api/v1".to_string(),
        };

        (status, Json(problem)).into_response()
    }
}
