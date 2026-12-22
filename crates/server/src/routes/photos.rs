use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderName, StatusCode, header};
use family_tablet_model::{Caption, Photo, PhotoId};
use tokio::task;

use crate::access::{SignedInMember, Viewer};
use crate::api_error::ApiError;
use crate::app::App;
use crate::{photo_conversion, secret};

pub const MAX_UPLOAD_BYTES: usize = 25 << 20;
/// The image of an ID never changes. Only this browser may keep it.
const IMAGE_CACHING: &str = "private, max-age=31536000, immutable";

pub async fn list(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<Vec<Photo>>, ApiError> {
    Ok(Json(app.store.photos().await?))
}

pub async fn add(
    State(app): State<App>,
    _member: SignedInMember,
    file: Bytes,
) -> Result<StatusCode, ApiError> {
    let turn = app
        .photo_conversions
        .acquire()
        .await
        .map_err(|_| ApiError::Interrupted)?;
    let jpeg = task::spawn_blocking(move || photo_conversion::convert(&file))
        .await
        .map_err(|_| ApiError::Interrupted)??;
    drop(turn);

    let file_name = format!("{}.jpg", secret::random_token()?);
    app.photo_folder.add(&file_name, &jpeg).await?;
    app.store.add_photo(&file_name).await?;
    app.changes.send_replace(());
    Ok(StatusCode::NO_CONTENT)
}

pub async fn set_caption(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
    Json(caption): Json<Caption>,
) -> Result<StatusCode, ApiError> {
    if !app.store.set_caption(PhotoId::new(id), &caption).await? {
        return Err(ApiError::NotFound);
    }
    app.changes.send_replace(());
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
) -> Result<StatusCode, ApiError> {
    let file_name = app.store.remove_photo(PhotoId::new(id)).await?;
    let file_name = file_name.ok_or(ApiError::NotFound)?;
    app.changes.send_replace(());
    if let Err(error) = app.photo_folder.remove(&file_name).await {
        tracing::error!("the file {file_name} of a removed photo is left: {error}");
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn image(
    State(app): State<App>,
    _viewer: Viewer,
    Path(id): Path<u32>,
) -> Result<([(HeaderName, &'static str); 2], Vec<u8>), ApiError> {
    let file_name = app.store.photo_file_name(PhotoId::new(id)).await?;
    let jpeg = app
        .photo_folder
        .read(&file_name.ok_or(ApiError::NotFound)?)
        .await?;
    let headers = [
        (header::CONTENT_TYPE, "image/jpeg"),
        (header::CACHE_CONTROL, IMAGE_CACHING),
    ];
    Ok((headers, jpeg))
}
