use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use family_tablet_model::{Credentials, Member};
use jiff::{SignedDuration, Timestamp};
use tokio::task;

use crate::access::{CookieKind, SignedInMember};
use crate::api_error::ApiError;
use crate::app::App;
use crate::attempt_limiter::Target;
use crate::secret::SecretHash;
use crate::{password, secret};

pub async fn show(member: SignedInMember) -> Json<Member> {
    Json(Member {
        id: member.id,
        name: member.name,
    })
}

pub async fn sign_in(
    State(app): State<App>,
    jar: CookieJar,
    Json(credentials): Json<Credentials>,
) -> Result<(CookieJar, Json<Member>), ApiError> {
    let member = app.store.member(credentials.name.trim()).await?;
    let target = member
        .as_ref()
        .map_or(Target::UnknownMember, |member| Target::Member(member.id));
    if !app.limiter.try_attempt(target).await {
        return Err(ApiError::TooManyAttempts);
    }
    let hash = member.as_ref().map_or_else(
        || app.decoy_password_hash.to_string(),
        |member| member.password_hash.clone(),
    );
    let is_right = check_password(&app, credentials.password, hash).await?;
    let member = member.filter(|_| is_right).ok_or(ApiError::Unauthorized)?;
    app.limiter.clear(target).await;

    let token = secret::random_token()?;
    let now = Timestamp::now();
    let expires_at = now + SignedDuration::from_hours(24 * CookieKind::Member.lifetime_days());
    app.store
        .add_session(member.id, &SecretHash::of(&token), now, expires_at)
        .await?;
    let cookie = CookieKind::Member.cookie(token, app.transport);
    Ok((
        jar.add(cookie),
        Json(Member {
            id: member.id,
            name: member.name,
        }),
    ))
}

pub async fn sign_out(
    State(app): State<App>,
    jar: CookieJar,
    member: SignedInMember,
) -> Result<(CookieJar, StatusCode), ApiError> {
    app.store.remove_session(&member.session).await?;
    let cookie = CookieKind::Member.expired_cookie(app.transport);
    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}

async fn check_password(app: &App, password: String, hash: String) -> Result<bool, ApiError> {
    if password.len() > password::MAX_BYTES {
        return Ok(false);
    }
    let _permit = app
        .password_checks
        .acquire()
        .await
        .map_err(|_| ApiError::Interrupted)?;
    task::spawn_blocking(move || password::verify(&password, &hash))
        .await
        .map_err(|_| ApiError::Interrupted)
}
