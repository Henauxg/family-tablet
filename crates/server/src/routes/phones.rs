//! The family's Android app.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use family_tablet_model::{FirebaseOptions, PhoneRegistration};
use jiff::{SignedDuration, Timestamp};

use crate::access::{CookieKind, SignedInMember};
use crate::api_error::ApiError;
use crate::app::App;

/// Several times the length of Firebase's IDs.
const MAX_ID_BYTES: usize = 4096;

pub async fn options(
    State(app): State<App>,
    _member: SignedInMember,
) -> Result<Json<FirebaseOptions>, ApiError> {
    let firebase = app.phones.firebase().ok_or(ApiError::NotFound)?;
    Ok(Json(firebase.options().clone()))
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
    let expires_at =
        Timestamp::now() + SignedDuration::from_hours(24 * CookieKind::Phone.lifetime_days());
    app.store
        .add_phone(&member.session, &registration.installation_id, expires_at)
        .await?;
    let cookie = CookieKind::Phone.cookie(member.token, app.transport);
    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}
