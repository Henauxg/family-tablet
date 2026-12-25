use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use family_tablet_model::{Credentials, Member, NewPassword, SignInCode};
use jiff::{SignedDuration, Timestamp};
use tokio::task;

use crate::access::{CookieKind, MemberInAnyApp, SignedInMember};
use crate::api_error::ApiError;
use crate::app::App;
use crate::attempt_limiter::Target;
use crate::secret::SecretHash;
use crate::store::CodeCarrier;
use crate::{password, secret};

/// Long enough to go from the browser to the app.
const LINK_CODE_LIFETIME: SignedDuration = SignedDuration::from_mins(5);
/// Long enough to download the app, and to get through Android's warnings.
const FILE_CODE_LIFETIME: SignedDuration = SignedDuration::from_mins(30);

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
    let expires_at = CookieKind::Member.expires_at(now);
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
    MemberInAnyApp(member): MemberInAnyApp,
) -> Result<(CookieJar, StatusCode), ApiError> {
    app.store.remove_session(&member.session).await?;
    let cookie = CookieKind::Member.expired_cookie(app.transport);
    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}

/// Gives a code that opens a session of its own in the Android app.
pub async fn create_code(
    State(app): State<App>,
    member: SignedInMember,
) -> Result<Json<SignInCode>, ApiError> {
    Ok(Json(new_code(&app, &member, CodeCarrier::Link).await?))
}

/// Replaces the last code of this member's session with the same carrier.
pub async fn new_code(
    app: &App,
    member: &SignedInMember,
    carrier: CodeCarrier,
) -> Result<SignInCode, ApiError> {
    let lifetime = match carrier {
        CodeCarrier::Link => LINK_CODE_LIFETIME,
        CodeCarrier::File => FILE_CODE_LIFETIME,
    };
    let code = secret::random_token()?;
    let expires_at = Timestamp::now() + lifetime;
    app.store
        .set_sign_in_code(&member.session, carrier, &SecretHash::of(&code), expires_at)
        .await?;
    Ok(SignInCode { code })
}

pub async fn sign_in_with_code(
    State(app): State<App>,
    jar: CookieJar,
    Json(given): Json<SignInCode>,
) -> Result<(CookieJar, Json<Member>), ApiError> {
    if !app.limiter.try_attempt(Target::SignInCode).await {
        return Err(ApiError::TooManyAttempts);
    }
    let token = secret::random_token()?;
    let now = Timestamp::now();
    let member = app
        .store
        .use_sign_in_code(
            &SecretHash::of(&given.code),
            &SecretHash::of(&token),
            now,
            CookieKind::Member.expires_at(now),
        )
        .await?
        .ok_or(ApiError::Unauthorized)?;
    app.limiter.clear(Target::SignInCode).await;
    let cookie = CookieKind::Member.cookie(token, app.transport);
    Ok((jar.add(cookie), Json(member)))
}

async fn check_password(app: &App, password: String, hash: String) -> Result<bool, ApiError> {
    if password.len() > NewPassword::MAX_BYTES {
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
