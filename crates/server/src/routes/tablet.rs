//! What a tablet asks for itself.

use std::time::Duration;

use axum::Json;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::Response;
use axum_extra::extract::CookieJar;
use chrono::{TimeDelta, Utc};
use family_tablet_model::{PairingCode, TabletId, TabletState, TabletUpdate};
use tokio::time;

use crate::access::{CookieKind, PairedTablet};
use crate::api_error::ApiError;
use crate::app::App;
use crate::attempt_limiter::Target;
use crate::secret;
use crate::secret::SecretHash;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(10);
/// The tablet sends nothing yet, so a large message is not from it.
const MAX_MESSAGE_BYTES: usize = 1024;
/// Covers every time zone, as the server does not know the tablet's.
const PAST_MARGIN: TimeDelta = TimeDelta::days(1);

pub async fn pair(
    State(app): State<App>,
    jar: CookieJar,
    Json(typed): Json<PairingCode>,
) -> Result<(CookieJar, StatusCode), ApiError> {
    if !app.limiter.try_attempt(Target::Pairing).await {
        return Err(ApiError::TooManyAttempts);
    }
    let code = SecretHash::of(&secret::normalized_code(&typed.code));
    let token = secret::random_token()?;
    if !app
        .store
        .pair_tablet(&code, &SecretHash::of(&token), Utc::now())
        .await?
    {
        return Err(ApiError::Unauthorized);
    }
    let cookie = CookieKind::Tablet.cookie(token, app.transport);
    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}

/// Answers the state, and renews the cookie, so that a tablet in use never expires.
pub async fn state(
    State(app): State<App>,
    jar: CookieJar,
    tablet: PairedTablet,
) -> Result<(CookieJar, Json<TabletState>), ApiError> {
    let cookie = CookieKind::Tablet.cookie(tablet.token, app.transport);
    Ok((jar.add(cookie), Json(current_state(&app).await?)))
}

pub async fn socket(
    State(app): State<App>,
    tablet: PairedTablet,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(async move |socket| {
            if let Err(error) = send_updates(&app, tablet.id, socket).await {
                tracing::warn!("a tablet's socket stopped: {error:#}");
            }
        })
}

/// Sends the state now and at each change, until the tablet leaves or is removed.
async fn send_updates(app: &App, tablet: TabletId, mut socket: WebSocket) -> anyhow::Result<()> {
    let mut changes = app.changes.subscribe();
    changes.mark_changed();
    let mut heartbeat = time::interval(HEARTBEAT_INTERVAL);
    loop {
        let update = tokio::select! {
            changed = changes.changed() => {
                changed?;
                TabletUpdate::State(current_state(app).await?)
            }
            _ = heartbeat.tick() => TabletUpdate::Heartbeat,
            message = socket.recv() => match message {
                Some(Ok(Message::Text(_) | Message::Binary(_) | Message::Ping(_) | Message::Pong(_))) => continue,
                Some(Ok(Message::Close(_)) | Err(_)) | None => return Ok(()),
            },
        };
        if !app.store.has_tablet(tablet).await? {
            return Ok(());
        }
        let text = serde_json::to_string(&update)?;
        if socket.send(Message::Text(text.into())).await.is_err() {
            return Ok(());
        }
    }
}

async fn current_state(app: &App) -> Result<TabletState, ApiError> {
    let events = app
        .store
        .events_since((Utc::now() - PAST_MARGIN).naive_utc())
        .await?;
    Ok(TabletState { events })
}
