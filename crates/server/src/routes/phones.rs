//! The family's Android app.

use std::time::Duration;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use family_tablet_model::{FamilyPhone, FirebaseOptions, PhoneRegistration};
use jiff::Timestamp;

use crate::access::{CookieKind, SignedInMember};
use crate::api_error::ApiError;
use crate::app::App;

/// Several times the length of Firebase's IDs.
const MAX_ID_BYTES: usize = 4096;
/// The time to lock the phone, as the app says.
const TEST_RING_DELAY: Duration = Duration::from_secs(10);

pub async fn options(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<FirebaseOptions>, ApiError> {
    let firebase = app.phones.firebase().ok_or(ApiError::NotFound)?;
    Ok(Json(firebase.options().clone()))
}

pub async fn list(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<Vec<FamilyPhone>>, ApiError> {
    Ok(Json(app.store.phones(Timestamp::now()).await?))
}

/// Makes the calls ring on this phone. The session lasts longer from now on: a phone must not stop
/// ringing because nobody opened the app for some months.
pub async fn register(
    State(app): State<App>,
    jar: CookieJar,
    member: SignedInMember,
    Json(registration): Json<PhoneRegistration>,
) -> Result<(CookieJar, StatusCode), ApiError> {
    if registration.installation_id.is_empty() || registration.installation_id.len() > MAX_ID_BYTES
    {
        return Err(ApiError::Invalid);
    }
    let expires_at = CookieKind::Phone.expires_at(Timestamp::now());
    app.store
        .add_phone(&member.session, &registration.installation_id, expires_at)
        .await?;
    let cookie = CookieKind::Phone.cookie(member.token, app.transport);
    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}

/// Rings on this phone in a moment, so that its owner knows that a call will.
pub async fn test_ring(
    State(app): State<App>,
    member: SignedInMember,
) -> Result<StatusCode, ApiError> {
    let installation_id = app.store.installation_id(&member.session).await?;
    let installation_id = installation_id.ok_or(ApiError::NotFound)?;
    if app.phones.test(installation_id, TEST_RING_DELAY) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}
