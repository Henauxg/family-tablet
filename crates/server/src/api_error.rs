use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

use crate::photo_conversion::PhotoError;
use crate::store::StoreError;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("not signed in")]
    Unauthorized,
    #[error("not found")]
    NotFound,
    #[error("too many attempts")]
    TooManyAttempts,
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("no randomness: {0}")]
    Random(#[from] getrandom::Error),
    #[error(transparent)]
    Photo(#[from] PhotoError),
    #[error("a file failed: {0}")]
    File(#[from] std::io::Error),
    #[error("there is no place left")]
    Full,
    #[error("calls are not set up")]
    CallsNotSetUp,
    #[error("no call token: {0:#}")]
    CallToken(anyhow::Error),
    #[error("a task stopped before its end")]
    Interrupted,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::TooManyAttempts => StatusCode::TOO_MANY_REQUESTS,
            Self::Full => StatusCode::CONFLICT,
            Self::CallsNotSetUp => StatusCode::SERVICE_UNAVAILABLE,
            Self::Photo(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Store(_)
            | Self::Random(_)
            | Self::File(_)
            | Self::CallToken(_)
            | Self::Interrupted => {
                tracing::error!("a request failed: {self}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        status.into_response()
    }
}
