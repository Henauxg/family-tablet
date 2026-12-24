//! What a tablet asks for itself.

use std::time::Duration;

use axum::Json;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::{HeaderName, StatusCode};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::CookieJar;
use family_tablet_model::{
    ContactCard, PairingCode, TabletId, TabletReport, TabletState, TabletUpdate,
};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use tokio::time;

use crate::access::{CookieKind, PairedTablet};
use crate::api_error::ApiError;
use crate::app::App;
use crate::attempt_limiter::Target;
use crate::secret;
use crate::secret::SecretHash;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(10);
/// Several times the longest report.
const MAX_MESSAGE_BYTES: usize = 16 << 10;
const CLEAR_SITE_DATA: HeaderName = HeaderName::from_static("clear-site-data");
/// Covers every time zone, as the server does not know the tablet's.
const PAST_MARGIN: SignedDuration = SignedDuration::from_hours(24);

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
        .pair_tablet(&code, &SecretHash::of(&token), Timestamp::now())
        .await?
    {
        return Err(ApiError::Unauthorized);
    }
    let cookie = CookieKind::Tablet.cookie(token, app.transport);
    Ok((jar.add(cookie), StatusCode::NO_CONTENT))
}

/// Answers the state, and renews the cookie, so that a tablet in use never expires.
/// A tablet that was removed must also forget the photos it kept, once: a new tablet keeps the
/// files of the page, which it needs to start without the internet.
pub async fn state(
    State(app): State<App>,
    jar: CookieJar,
    tablet: Result<PairedTablet, ApiError>,
) -> Result<Response, ApiError> {
    let tablet = match tablet {
        Ok(tablet) => tablet,
        Err(ApiError::Unauthorized) if CookieKind::Tablet.is_in(&jar, app.transport) => {
            let jar = jar.add(CookieKind::Tablet.expired_cookie(app.transport));
            let headers = [(CLEAR_SITE_DATA, r#""cache""#)];
            return Ok((headers, jar, ApiError::Unauthorized).into_response());
        }
        Err(error) => return Err(error),
    };
    let cookie = CookieKind::Tablet.cookie(tablet.token, app.transport);
    Ok((jar.add(cookie), Json(current_state(&app).await?)).into_response())
}

pub async fn socket(
    State(app): State<App>,
    tablet: PairedTablet,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(async move |socket| {
            if let Err(error) = follow(&app, tablet.id, socket).await {
                tracing::warn!("a tablet's socket stopped: {error:#}");
            }
        })
}

/// Sends the state now and at each change, and keeps what the tablet reports, until it leaves or is
/// removed.
async fn follow(app: &App, tablet: TabletId, mut socket: WebSocket) -> anyhow::Result<()> {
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
                Some(Ok(Message::Text(text))) => {
                    if !keep_report(app, tablet, &text).await? {
                        return Ok(());
                    }
                    continue;
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => return Ok(()),
                Some(Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_))) => continue,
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

/// Returns `false` when the tablet was removed.
async fn keep_report(app: &App, tablet: TabletId, text: &str) -> anyhow::Result<bool> {
    // A page older than the server still gets its messages.
    let report: TabletReport = match serde_json::from_str(text) {
        Ok(report) => report,
        Err(error) => {
            tracing::warn!("a tablet sent a bad report: {error}");
            return Ok(true);
        }
    };
    let is_known = app
        .store
        .set_report(tablet, &report, Timestamp::now())
        .await?;
    app.reports.send_replace(());
    Ok(is_known)
}

async fn current_state(app: &App) -> Result<TabletState, ApiError> {
    let events = app
        .store
        .events_since(TimeZone::UTC.to_datetime(Timestamp::now() - PAST_MARGIN))
        .await?;
    Ok(TabletState {
        events,
        contacts: app
            .store
            .contacts()
            .await?
            .into_iter()
            .map(ContactCard::from)
            .collect(),
        photos: app.store.photos().await?,
        settings: app.store.settings().await?,
    })
}
