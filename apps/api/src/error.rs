//! API error type that renders as a clean JSON error response.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

#[derive(Debug)]
pub enum ApiError {
    NotFound(String),
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::NotFound(m) => (StatusCode::NOT_FOUND, m),
            ApiError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR, m),
        };
        if status == StatusCode::INTERNAL_SERVER_ERROR {
            tracing::error!(error = %message, "request failed");
        }
        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => ApiError::NotFound("not found".into()),
            other => ApiError::Internal(format!("database error: {other}")),
        }
    }
}

impl From<rustpulse_core::Error> for ApiError {
    fn from(e: rustpulse_core::Error) -> Self {
        match e {
            rustpulse_core::Error::NotFound(m) => ApiError::NotFound(m),
            rustpulse_core::Error::Database(db) => ApiError::from(db),
            rustpulse_core::Error::Other(m) => ApiError::Internal(m),
        }
    }
}
