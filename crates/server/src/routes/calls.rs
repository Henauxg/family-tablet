//! Calls from a tablet to the family's pages.

use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use family_tablet_model::{CallId, CallSignal, CallUpdate};
use tokio::time;

use crate::access::{PairedTablet, SignedInMember};
use crate::api_error::ApiError;
use crate::app::App;
use crate::routes::feed;
use crate::switchboard::{Ring, Wire};

const RINGING_TIME: Duration = Duration::from_secs(45);
/// Tells each page that the server is there.
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
/// Several times the longest WebRTC description.
const MAX_MESSAGE_BYTES: usize = 64 << 10;

/// The calls that ring for the member, as they start and stop.
pub async fn ringing(
    State(app): State<App>,
    member: SignedInMember,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(async move |socket| {
            let changes = app.switchboard.changes();
            let calls = || async { Ok(app.switchboard.calls_for(member.id)) };
            if let Err(error) = feed::send(&app, &member.session, socket, changes, calls).await {
                tracing::warn!("a page stopped ringing: {error:#}");
            }
        })
}

pub async fn decline(
    State(app): State<App>,
    member: SignedInMember,
    Path(id): Path<u32>,
) -> Result<StatusCode, ApiError> {
    if !app.switchboard.decline(CallId::new(id), member.id) {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Answers a call. The socket lasts as long as the call.
pub async fn answer(
    State(app): State<App>,
    member: SignedInMember,
    Path(id): Path<u32>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(async move |mut socket| {
            let result = match app.switchboard.answer(CallId::new(id), member.id) {
                Some(wire) => talk(&app, socket, wire).await,
                None => send(&mut socket, &CallUpdate::Unanswered).await.map(drop),
            };
            log_failure(result);
        })
}

/// Calls a contact from a tablet. The socket lasts as long as the call.
pub async fn place(
    State(app): State<App>,
    tablet: PairedTablet,
    Path(contact): Path<u32>,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(async move |mut socket| {
            let result = async {
                let contacts = app.store.contacts().await?;
                let contact = contacts.into_iter().find(|known| known.id.get() == contact);
                let Some(contact) = contact else {
                    return send(&mut socket, &CallUpdate::NoContact).await.map(drop);
                };
                let name = app.store.tablet_name(tablet.id).await?;
                let ring = app.switchboard.ring(contact.draft.member, tablet.id, name);
                let phones = app.phones.ring(contact.draft.member, tablet.id, ring.id());
                let answer = wait(&mut socket, ring).await;
                drop(phones);
                match answer? {
                    Some(wire) => talk(&app, socket, wire).await,
                    None => Ok(()),
                }
            };
            log_failure(result.await);
        })
}

/// Waits for an answer while the tablet does. It returns `None` when the call is over.
async fn wait(socket: &mut WebSocket, mut ring: Ring) -> anyhow::Result<Option<Wire>> {
    let mut heartbeat = time::interval(HEARTBEAT_INTERVAL);
    let end = time::sleep(RINGING_TIME);
    tokio::pin!(end);
    loop {
        let is_there = tokio::select! {
            wire = ring.answer() => match wire {
                Some(wire) => return Ok(Some(wire)),
                None => {
                    send(socket, &CallUpdate::Unanswered).await?;
                    false
                }
            },
            () = &mut end => {
                send(socket, &CallUpdate::Unanswered).await?;
                false
            }
            _ = heartbeat.tick() => send(socket, &CallUpdate::Heartbeat).await?,
            message = socket.recv() => {
                !matches!(message, Some(Ok(Message::Close(_)) | Err(_)) | None)
            }
        };
        if !is_there {
            return Ok(None);
        }
    }
}

/// Passes each side's signals to the other, until one of them leaves.
async fn talk(app: &App, mut socket: WebSocket, mut wire: Wire) -> anyhow::Result<()> {
    let answered = CallUpdate::Answered(app.ice_servers().await);
    let mut is_there = send(&mut socket, &answered).await?;
    let mut heartbeat = time::interval(HEARTBEAT_INTERVAL);
    while is_there {
        is_there = tokio::select! {
            signal = wire.receive() => match signal {
                Some(signal) => send(&mut socket, &CallUpdate::Signal(signal)).await?,
                None => false,
            },
            _ = heartbeat.tick() => send(&mut socket, &CallUpdate::Heartbeat).await?,
            message = socket.recv() => match message {
                Some(Ok(Message::Text(text))) => {
                    let signal: CallSignal = serde_json::from_str(&text)?;
                    wire.send(signal)
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => false,
                Some(Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_))) => true,
            },
        };
    }
    Ok(())
}

/// Returns `false` when the page is gone.
async fn send(socket: &mut WebSocket, update: &CallUpdate) -> anyhow::Result<bool> {
    let text = serde_json::to_string(update)?;
    Ok(socket.send(Message::Text(text.into())).await.is_ok())
}

fn log_failure(result: anyhow::Result<()>) {
    if let Err(error) = result {
        tracing::warn!("a call stopped: {error:#}");
    }
}
