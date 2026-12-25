use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use thiserror::Error;

use crate::photo_conversion::PhotoError;
use crate::store::StoreError;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("not signed in")]
    Unauthorized,
    #[error("the phone app is too old")]
    AppTooOld,
    #[error("not found")]
    NotFound,
    #[error("the request makes no sense")]
    Invalid,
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
    #[error("a task stopped before its end")]
    Interrupted,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::AppTooOld => StatusCode::UPGRADE_REQUIRED,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::TooManyAttempts => StatusCode::TOO_MANY_REQUESTS,
            Self::Full => StatusCode::CONFLICT,
            Self::Photo(_) | Self::Invalid => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Store(_) | Self::Random(_) | Self::File(_) | Self::Interrupted => {
                tracing::error!("a request failed: {self}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        status.into_response()
    }
}
