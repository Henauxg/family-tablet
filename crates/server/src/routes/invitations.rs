//! What someone with an invitation's link can do. A wrong, an old and a used code get the same
//! answer.

use axum::Json;
use axum::extract::State;
use axum_extra::extract::CookieJar;
use family_tablet_model::{
    Invitation, InvitationAnswer, InvitationCode, InvitedContact, NewPassword, Welcome,
};
use jiff::Timestamp;
use tokio::task;

use crate::access::CookieKind;
use crate::api_error::ApiError;
use crate::app::App;
use crate::attempt_limiter::Target;
use crate::secret::SecretHash;
use crate::{password, secret};

/// Says who the invitation is for, and leaves it as it is.
pub async fn show(
    State(app): State<App>,
    Json(typed): Json<InvitationCode>,
) -> Result<Json<Invitation>, ApiError> {
    let (_, invitation) = find(&app, &typed.code).await?;
    Ok(Json(invitation))
}

/// Uses up the invitation: it makes the account, or changes its password, and signs in.
pub async fn accept(
    State(app): State<App>,
    jar: CookieJar,
    Json(answer): Json<InvitationAnswer>,
) -> Result<(CookieJar, Json<Welcome>), ApiError> {
    let (code, _) = find(&app, &answer.code).await?;
    let password_hash = hash_password(&app, answer.password).await?;
    let token = secret::random_token()?;
    let now = Timestamp::now();
    let welcome = app
        .store
        .accept_invitation(
            &code,
            &password_hash,
            &SecretHash::of(&token),
            now,
            CookieKind::Member.expires_at(now),
        )
        .await?
        .ok_or(ApiError::Unauthorized)?;
    if welcome.contact == InvitedContact::OnTablet {
        app.changes.send_replace(());
    }
    let cookie = CookieKind::Member.cookie(token, app.transport);
    Ok((jar.add(cookie), Json(welcome)))
}

async fn find(app: &App, typed: &str) -> Result<(SecretHash, Invitation), ApiError> {
    if !app.limiter.try_attempt(Target::Invitation).await {
        return Err(ApiError::TooManyAttempts);
    }
    let code = SecretHash::of(&secret::normalized_code(typed));
    let invitation = app.store.invitation(&code, Timestamp::now()).await?;
    let invitation = invitation.ok_or(ApiError::Unauthorized)?;
    app.limiter.clear(Target::Invitation).await;
    Ok((code, invitation))
}

async fn hash_password(app: &App, password: NewPassword) -> Result<String, ApiError> {
    let _permit = app
        .password_checks
        .acquire()
        .await
        .map_err(|_| ApiError::Interrupted)?;
    task::spawn_blocking(move || password::hash(password.as_str()))
        .await
        .map_err(|_| ApiError::Interrupted)?
        .map_err(|_| ApiError::Interrupted)
}
