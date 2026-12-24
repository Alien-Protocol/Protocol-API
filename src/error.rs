use axum::{Json, http::StatusCode, response::IntoResponse, response::Response};
use redis::RedisError;
use serde_json::json;
use thiserror::Error;

pub type Return<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{message}")]
    BadRequest { message: String },

    #[error("{message}")]
    Unauthorized { message: String },

    #[error("{message}")]
    NotFound { message: String },

    #[error("{message}")]
    Forbidden { message: String },

    #[error("{message}")]
    Internal { message: String },

    #[error("{message}")]
    DatabaseError { message: String },

    #[error("{message}")]
    ValkeyError { message: String },
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::BadRequest { .. } => StatusCode::BAD_REQUEST,

            Self::Unauthorized { .. } => StatusCode::UNAUTHORIZED,

            Self::DatabaseError { .. } | Self::Internal { .. } | Self::ValkeyError { .. } => {
                StatusCode::INTERNAL_SERVER_ERROR
            }

            Self::Forbidden { .. } => StatusCode::FORBIDDEN,

            Self::NotFound { .. } => StatusCode::NOT_FOUND,
        };

        let message = self.to_string();

        if status.is_server_error() {
            tracing::error!("Internal Server Error {}", status);
            return (status, Json(json!({"error" : "Internal Server error!!"}))).into_response();
        }

        (status, Json(json!( {"error" : message}))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        Self::DatabaseError {
            message: err.to_string(),
        }
    }
}

impl From<redis::RedisError> for AppError {
    fn from(err: RedisError) -> Self {
        Self::ValkeyError {
            message: err.to_string(),
        }
    }
}
