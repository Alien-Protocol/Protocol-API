use axum::{Json, http::StatusCode, response::IntoResponse, response::Response};
use redis::RedisError;
use serde_json::json;
use soroban_client::error::Error as SoroError;
use sqlx::Error;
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

    #[error("{message}")]
    StellarError { message: String },
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::BadRequest { .. } => StatusCode::BAD_REQUEST,

            Self::Unauthorized { .. } => StatusCode::UNAUTHORIZED,

            Self::DatabaseError { .. }
            | Self::Internal { .. }
            | Self::ValkeyError { .. }
            | Self::StellarError { .. } => StatusCode::INTERNAL_SERVER_ERROR,

            Self::Forbidden { .. } => StatusCode::FORBIDDEN,

            Self::NotFound { .. } => StatusCode::NOT_FOUND,
        };

        let message = self.to_string();

        if status.is_server_error() {
            tracing::error!(%status, error = ?self, "Request failed");
            return (status, Json(json!({"error" : "Internal Server error!!"}))).into_response();
        }

        (status, Json(json!( {"error" : message}))).into_response()
    }
}

impl From<Error> for AppError {
    fn from(err: Error) -> Self {
        match err {
            Error::ColumnNotFound(msg) => Self::DatabaseError { message: msg },
            Error::RowNotFound => Self::NotFound {
                message: "Row not found in Table".to_owned(),
            },
            Error::ColumnIndexOutOfBounds { index, len } => Self::BadRequest {
                message: format!("Column Index out of bounds {} {}", index, len),
            },

            _ => Self::DatabaseError {
                message: "SomeThing want wrong !".to_owned(),
            },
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

impl From<SoroError> for AppError {
    fn from(err: SoroError) -> Self {
        Self::StellarError {
            message: err.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AppError;

    #[test]
    fn converts_column_not_found() {
        let err = AppError::from(sqlx::Error::ColumnNotFound("email".to_owned()));

        assert!(matches!(
            err,
            AppError::DatabaseError { message } if message == "email"
        ));
    }

    #[test]
    fn converts_row_not_found() {
        let err = AppError::from(sqlx::Error::RowNotFound);

        assert!(matches!(
            err,
            AppError::NotFound { message }
                if message == "Row not found in Table"
        ));
    }

    #[test]
    fn converts_column_index_out_of_bounds() {
        let err = AppError::from(sqlx::Error::ColumnIndexOutOfBounds { index: 5, len: 3 });

        assert!(matches!(
            err,
            AppError::BadRequest { message }
                if message == "Column Index out of bounds 5 3"
        ));
    }

    #[test]
    fn converts_other_database_errors() {
        let err = AppError::from(sqlx::Error::PoolClosed);

        assert!(matches!(
            err,
            AppError::DatabaseError { message }
                if message == "SomeThing want wrong !"
        ));
    }
}
