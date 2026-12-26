//! The requests to the server.

use family_tablet_model::{
    CallId, Caption, Contact, ContactDraft, ContactId, Credentials, Event, EventDraft, EventId,
    FaceFrame, FamilyPhone, Invitation, InvitationAnswer, InvitationCode, Member, PairingCode,
    PhoneApp, PhoneId, Photo, PhotoId, SettingsChange, SignInCode, Tablet, TabletId, TabletName,
    TabletSettings, Welcome, paths,
};
use gloo_net::http::{Request, RequestBuilder, Response};
use js_sys::Uint8Array;
use serde::Serialize;

use crate::texts::AdminTexts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiError {
    SignedOut,
    AppTooOld,
    TooManyAttempts,
    Refused,
    Unreachable,
}

impl ApiError {
    /// What the reader of the page must know.
    pub fn message(self) -> &'static str {
        let texts = &AdminTexts::of_reader().errors;
        match self {
            Self::SignedOut => texts.signed_out,
            Self::AppTooOld => texts.app_too_old,
            Self::TooManyAttempts => texts.too_many_attempts,
            Self::Refused => texts.refused,
            Self::Unreachable => texts.unreachable,
        }
    }
}

pub async fn current_member() -> Result<Member, ApiError> {
    read(send(Request::get(paths::SESSION)).await?).await
}

pub async fn sign_in(credentials: &Credentials) -> Result<Member, ApiError> {
    read(send_json(Request::post(paths::SESSION), credentials).await?).await
}

pub async fn sign_out() -> Result<(), ApiError> {
    send(Request::delete(paths::SESSION)).await.map(drop)
}

/// A dead link gives `ApiError::SignedOut`, here and in `accept_invitation`.
pub async fn invitation(code: String) -> Result<Invitation, ApiError> {
    read(send_json(Request::post(paths::INVITATION), &InvitationCode { code }).await?).await
}

pub async fn accept_invitation(answer: &InvitationAnswer) -> Result<Welcome, ApiError> {
    read(send_json(Request::post(paths::INVITATION_PASSWORD), answer).await?).await
}

pub async fn create_sign_in_code() -> Result<SignInCode, ApiError> {
    read(send(Request::post(paths::SIGN_IN_CODE)).await?).await
}

pub async fn events() -> Result<Vec<Event>, ApiError> {
    read(send(Request::get(paths::EVENTS)).await?).await
}

pub async fn add_event(draft: &EventDraft) -> Result<(), ApiError> {
    send_json(Request::post(paths::EVENTS), draft)
        .await
        .map(drop)
}

pub async fn update_event(id: EventId, draft: &EventDraft) -> Result<(), ApiError> {
    send_json(
        Request::put(&format!("{}/{}", paths::EVENTS, id.get())),
        draft,
    )
    .await
    .map(drop)
}

pub async fn remove_event(id: EventId) -> Result<(), ApiError> {
    send(Request::delete(&format!("{}/{}", paths::EVENTS, id.get())))
        .await
        .map(drop)
}

pub async fn photos() -> Result<Vec<Photo>, ApiError> {
    read(send(Request::get(paths::PHOTOS)).await?).await
}

pub async fn add_photo(file: &[u8]) -> Result<(), ApiError> {
    send_file(Request::post(paths::PHOTOS), file).await
}

pub async fn set_caption(id: PhotoId, caption: &Caption) -> Result<(), ApiError> {
    send_json(
        Request::put(&format!("{}/{}", paths::PHOTOS, id.get())),
        caption,
    )
    .await
    .map(drop)
}

pub async fn remove_photo(id: PhotoId) -> Result<(), ApiError> {
    send(Request::delete(&format!("{}/{}", paths::PHOTOS, id.get())))
        .await
        .map(drop)
}

pub async fn contacts() -> Result<Vec<Contact>, ApiError> {
    read(send(Request::get(paths::CONTACTS)).await?).await
}

pub async fn add_contact(draft: &ContactDraft) -> Result<(), ApiError> {
    send_json(Request::post(paths::CONTACTS), draft)
        .await
        .map(drop)
}

pub async fn update_contact(id: ContactId, draft: &ContactDraft) -> Result<(), ApiError> {
    send_json(
        Request::put(&format!("{}/{}", paths::CONTACTS, id.get())),
        draft,
    )
    .await
    .map(drop)
}

pub async fn remove_contact(id: ContactId) -> Result<(), ApiError> {
    send(Request::delete(&format!(
        "{}/{}",
        paths::CONTACTS,
        id.get()
    )))
    .await
    .map(drop)
}

/// The contact's face shows this part of the new photo.
pub async fn set_contact_photo(
    id: ContactId,
    file: &[u8],
    frame: FaceFrame,
) -> Result<(), ApiError> {
    send_file(Request::put(&paths::new_contact_photo(id, frame)), file).await
}

/// The contact's face shows another part of the photo that the server has.
pub async fn set_contact_frame(id: ContactId, frame: FaceFrame) -> Result<(), ApiError> {
    send_json(Request::put(&paths::contact_frame(id)), &frame)
        .await
        .map(drop)
}

pub async fn members() -> Result<Vec<Member>, ApiError> {
    read(send(Request::get(paths::MEMBERS)).await?).await
}

pub async fn decline_call(id: CallId) -> Result<(), ApiError> {
    send(Request::delete(&paths::call(id))).await.map(drop)
}

pub async fn phone_app() -> Result<PhoneApp, ApiError> {
    read(send(Request::get(paths::PHONE_APP)).await?).await
}

pub async fn phones() -> Result<Vec<FamilyPhone>, ApiError> {
    read(send(Request::get(paths::PHONE_LIST)).await?).await
}

pub async fn remove_phone(id: &PhoneId) -> Result<(), ApiError> {
    send(Request::delete(&format!("{}/{}", paths::PHONES, id.0)))
        .await
        .map(drop)
}

pub async fn settings() -> Result<TabletSettings, ApiError> {
    read(send(Request::get(paths::SETTINGS)).await?).await
}

pub async fn set_settings(settings: TabletSettings) -> Result<(), ApiError> {
    send_json(
        Request::put(paths::SETTINGS),
        &SettingsChange::from(settings),
    )
    .await
    .map(drop)
}

pub async fn tablets() -> Result<Vec<Tablet>, ApiError> {
    read(send(Request::get(paths::TABLETS)).await?).await
}

pub async fn create_pairing_code() -> Result<PairingCode, ApiError> {
    read(send(Request::post(paths::PAIRING_CODE)).await?).await
}

pub async fn rename_tablet(id: TabletId, name: Option<&TabletName>) -> Result<(), ApiError> {
    send_json(
        Request::put(&format!("{}/{}", paths::TABLETS, id.get())),
        &name,
    )
    .await
    .map(drop)
}

pub async fn remove_tablet(id: TabletId) -> Result<(), ApiError> {
    send(Request::delete(&format!("{}/{}", paths::TABLETS, id.get())))
        .await
        .map(drop)
}

async fn send(request: RequestBuilder) -> Result<Response, ApiError> {
    check(request.send().await)
}

async fn send_json(request: RequestBuilder, body: &impl Serialize) -> Result<Response, ApiError> {
    let request = request.json(body).map_err(|_| ApiError::Refused)?;
    check(request.send().await)
}

async fn send_file(request: RequestBuilder, file: &[u8]) -> Result<(), ApiError> {
    let request = request
        .body(Uint8Array::from(file))
        .map_err(|_| ApiError::Refused)?;
    check(request.send().await).map(drop)
}

fn check(answer: Result<Response, gloo_net::Error>) -> Result<Response, ApiError> {
    let answer = answer.map_err(|_| ApiError::Unreachable)?;
    match answer.status() {
        200..300 => Ok(answer),
        401 => Err(ApiError::SignedOut),
        426 => Err(ApiError::AppTooOld),
        429 => Err(ApiError::TooManyAttempts),
        400..500 => Err(ApiError::Refused),
        _ => Err(ApiError::Unreachable),
    }
}

async fn read<T: serde::de::DeserializeOwned>(answer: Response) -> Result<T, ApiError> {
    answer.json().await.map_err(|_| ApiError::Unreachable)
}
