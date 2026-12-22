use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use family_tablet_model::{Caption, Photo, PhotoId};

use crate::access::{SignedInMember, Viewer};
use crate::api_error::ApiError;
use crate::app::App;
use crate::photo_conversion;

pub const MAX_UPLOAD_BYTES: usize = 25 << 20;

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
    let file_name = app.keep_photo(file, photo_conversion::convert).await?;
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
    app.photo_folder.remove_or_log(&file_name).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn image(
    State(app): State<App>,
    _viewer: Viewer,
    Path(id): Path<u32>,
) -> Result<impl IntoResponse, ApiError> {
    let file_name = app.store.photo_file_name(PhotoId::new(id)).await?;
    app.photo_answer(file_name).await
}
