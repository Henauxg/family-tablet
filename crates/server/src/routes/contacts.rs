use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use family_tablet_model::{Contact, ContactDraft, ContactId};

use crate::access::{SignedInMember, Viewer};
use crate::api_error::ApiError;
use crate::app::App;
use crate::photo_conversion;

pub async fn list(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<Vec<Contact>>, ApiError> {
    Ok(Json(app.store.contacts().await?))
}

pub async fn add(
    State(app): State<App>,
    _member: SignedInMember,
    Json(draft): Json<ContactDraft>,
) -> Result<StatusCode, ApiError> {
    if !app.store.add_contact(&draft).await? {
        return Err(ApiError::Full);
    }
    app.changes.send_replace(());
    Ok(StatusCode::NO_CONTENT)
}

pub async fn update(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
    Json(draft): Json<ContactDraft>,
) -> Result<StatusCode, ApiError> {
    if !app.store.update_contact(ContactId::new(id), &draft).await? {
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
    let id = ContactId::new(id);
    let face = app.store.face_file_name(id).await?;
    if !app.store.remove_contact(id).await? {
        return Err(ApiError::NotFound);
    }
    app.changes.send_replace(());
    if let Some(face) = face {
        app.photo_folder.remove_or_log(&face).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn set_face(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
    file: Bytes,
) -> Result<StatusCode, ApiError> {
    let id = ContactId::new(id);
    let old = app.store.face_file_name(id).await?;
    let file_name = app.keep_photo(file, photo_conversion::face).await?;
    if !app.store.set_face(id, &file_name).await? {
        app.photo_folder.remove_or_log(&file_name).await;
        return Err(ApiError::NotFound);
    }
    app.changes.send_replace(());
    if let Some(old) = old {
        app.photo_folder.remove_or_log(&old).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn face(
    State(app): State<App>,
    _viewer: Viewer,
    Path(id): Path<u32>,
) -> Result<impl IntoResponse, ApiError> {
    let file_name = app.store.face_file_name(ContactId::new(id)).await?;
    app.photo_answer(file_name).await
}
