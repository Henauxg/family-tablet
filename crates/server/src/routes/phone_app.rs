//! The file of the Android app, which the phones install and update from.

use std::io::ErrorKind;

use axum::Json;
use axum::extract::State;
use axum::http::header;
use axum::response::IntoResponse;
use family_tablet_model::PhoneApp;
use sha2::{Digest, Sha256};
use tokio::fs;

use crate::access::SignedInMember;
use crate::api_error::ApiError;
use crate::app::App;
use crate::secret;

const CONTENT_TYPE: &str = "application/vnd.android.package-archive";
const DISPOSITION: &str = "attachment; filename=\"tablette-de-la-famille.apk\"";

pub async fn show(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<PhoneApp>, ApiError> {
    let file = read(&app).await?;
    Ok(Json(PhoneApp {
        sha256: secret::hexadecimal(&Sha256::digest(&file)),
    }))
}

pub async fn file(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<impl IntoResponse, ApiError> {
    let headers = [
        (header::CONTENT_TYPE, CONTENT_TYPE),
        (header::CONTENT_DISPOSITION, DISPOSITION),
    ];
    Ok((headers, read(&app).await?))
}

/// Read each time: a new version needs no restart.
async fn read(app: &App) -> Result<Vec<u8>, ApiError> {
    fs::read(&app.phone_app_file)
        .await
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => ApiError::NotFound,
            _ => error.into(),
        })
}
