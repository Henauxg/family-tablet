//! The file of the Android app, which the phones install and update from.

use std::io::ErrorKind;

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, header};
use axum::response::IntoResponse;
use family_tablet_model::PhoneApp;
use jiff::Timestamp;
use sha2::{Digest, Sha256};
use tokio::fs;

use crate::access::{MemberInAnyApp, SignedInMember};
use crate::api_error::ApiError;
use crate::app::App;
use crate::config::Transport;
use crate::routes::session;
use crate::store::CodeCarrier;
use crate::{apk, secret};

const CONTENT_TYPE: &str = "application/vnd.android.package-archive";
const DISPOSITION: &str = "attachment; filename=\"family-desk.apk\"";

/// The entry of the app's file that holds the server's note: see `InstallerNote.kt`.
const NOTE: u32 = 0x6661_6d69;

pub async fn show(
    State(app): State<App>,
    _member: MemberInAnyApp,
) -> Result<Json<PhoneApp>, ApiError> {
    let file = read(&app).await?;
    Ok(Json(PhoneApp {
        sha256: hash(&file),
        installed_at: installed_at(&app).await,
    }))
}

/// For an update: the app checks the hash of the whole file.
pub async fn file(
    State(app): State<App>,
    _member: MemberInAnyApp,
) -> Result<impl IntoResponse, ApiError> {
    Ok(download(read(&app).await?))
}

/// For an installation: the file holds a link like that of `OpenAppButton`, and the hash of the file
/// without it.
pub async fn installer(
    State(app): State<App>,
    member: SignedInMember,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let file = read(&app).await?;
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|host| host.to_str().ok())
    else {
        return Ok(download(file));
    };
    let scheme = match app.transport {
        Transport::HttpsOnly => "https",
        Transport::HttpAllowed => "http",
    };
    let code = session::new_code(&app, &member, CodeCarrier::File).await?;
    let link = code.app_link(&format!("{scheme}://{host}"));
    let note = format!("{link}\n{}", hash(&file));
    let marked = apk::with_entry(&file, NOTE, note.as_bytes());
    if marked.is_none() {
        tracing::warn!("the phone app has no signature to put the server's address beside");
    }
    Ok(download(marked.unwrap_or(file)))
}

fn download(file: Vec<u8>) -> impl IntoResponse {
    let headers = [
        (header::CONTENT_TYPE, CONTENT_TYPE),
        (header::CONTENT_DISPOSITION, DISPOSITION),
    ];
    (headers, file)
}

fn hash(file: &[u8]) -> String {
    secret::hexadecimal(&Sha256::digest(file))
}

async fn installed_at(app: &App) -> Option<Timestamp> {
    let file = fs::metadata(&app.phone_app_file).await.ok()?;
    Timestamp::try_from(file.modified().ok()?).ok()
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
