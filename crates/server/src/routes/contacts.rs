use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use family_tablet_model::{Contact, ContactDraft, ContactId, FaceFrame};

use crate::access::{SignedInMember, Viewer};
use crate::api_error::ApiError;
use crate::app::App;
use crate::photo_conversion;
use crate::store::ContactFiles;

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
    let files = app.store.contact_files(id).await?;
    if !app.store.remove_contact(id).await? {
        return Err(ApiError::NotFound);
    }
    app.changes.send_replace(());
    remove_files(&app, files).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Keeps the whole photo, for another frame later, and makes the face from it.
pub async fn set_photo(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
    Query(frame): Query<FaceFrame>,
    file: Bytes,
) -> Result<StatusCode, ApiError> {
    let id = ContactId::new(id);
    let old = app.store.contact_files(id).await?;
    let photo = app.keep_photo(file, photo_conversion::whole_photo).await?;
    let face = match app.keep_face(&photo, frame).await {
        Ok(face) => face,
        Err(error) => {
            app.photo_folder.remove_or_log(&photo).await;
            return Err(error);
        }
    };
    if !app.store.set_photo(id, &photo, &face, frame).await? {
        app.photo_folder.remove_or_log(&photo).await;
        app.photo_folder.remove_or_log(&face).await;
        return Err(ApiError::NotFound);
    }
    app.changes.send_replace(());
    remove_files(&app, old).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn set_frame(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
    Json(frame): Json<FaceFrame>,
) -> Result<StatusCode, ApiError> {
    let id = ContactId::new(id);
    let old = app.store.contact_files(id).await?;
    let photo = old.photo.ok_or(ApiError::NotFound)?;
    let face = app.keep_face(&photo, frame).await?;
    if !app.store.set_frame(id, &photo, &face, frame).await? {
        app.photo_folder.remove_or_log(&face).await;
        return Err(ApiError::NotFound);
    }
    app.changes.send_replace(());
    if let Some(face) = old.face {
        app.photo_folder.remove_or_log(&face).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn face(
    State(app): State<App>,
    _viewer: Viewer,
    Path(id): Path<u32>,
) -> Result<impl IntoResponse, ApiError> {
    let files = app.store.contact_files(ContactId::new(id)).await?;
    app.photo_answer(files.face).await
}

pub async fn photo(
    State(app): State<App>,
    _member: SignedInMember,
    Path(id): Path<u32>,
) -> Result<impl IntoResponse, ApiError> {
    let files = app.store.contact_files(ContactId::new(id)).await?;
    app.photo_answer(files.photo).await
}

async fn remove_files(app: &App, files: ContactFiles) {
    for file in files.into_names() {
        app.photo_folder.remove_or_log(&file).await;
    }
}
