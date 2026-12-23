//! Calls from a tablet to the family.

use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use family_tablet_model::{
    CallEnding, CallId, CallMessage, CallUpdate, PastCall, RouteReport, TabletId,
};
use jiff::{SignedDuration, Timestamp};
use tokio::time;

use crate::access::{PairedTablet, SignedInMember};
use crate::api_error::ApiError;
use crate::app::App;
use crate::routes::feed;
use crate::switchboard::{Answer, Ring, Wire};

const RINGING_TIME: Duration = Duration::from_secs(45);
/// Tells each page that the server is there.
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
/// Several times the longest WebRTC description.
const MAX_MESSAGE_BYTES: usize = 64 << 10;

/// One side of an answered call, for the server's log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Tablet,
    Family,
}

/// How an answered call went, seen from one side.
struct Talk {
    is_connected: bool,
    has_other_left: bool,
}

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

/// The last calls, whoever they were for.
pub async fn history(
    State(app): State<App>,
    member: SignedInMember,
    upgrade: WebSocketUpgrade,
) -> Response {
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(async move |socket| {
            let changes = app.past_calls.subscribe();
            let calls = || async { Ok(app.store.past_calls().await?) };
            if let Err(error) = feed::send(&app, &member.session, socket, changes, calls).await {
                tracing::warn!("a page no longer shows the past calls: {error:#}");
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
    let id = CallId::new(id);
    upgrade
        .max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(async move |mut socket| {
            let result = match app.switchboard.answer(id, member.id) {
                Some(wire) => talk(&app, id, Side::Family, socket, wire).await.map(drop),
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
        .on_upgrade(async move |socket| log_failure(call(&app, tablet.id, contact, socket).await))
}

/// Rings, joins the two sides, and keeps what became of the call.
async fn call(
    app: &App,
    tablet: TabletId,
    contact: u32,
    mut socket: WebSocket,
) -> anyhow::Result<()> {
    let contacts = app.store.contacts().await?;
    let contact = contacts.into_iter().find(|known| known.id.get() == contact);
    let Some(contact) = contact else {
        return send(&mut socket, &CallUpdate::NoContact).await.map(drop);
    };
    let tablet_name = app.store.tablet_name(tablet).await?;
    let member = contact.draft.member;
    let rang_at = Timestamp::now();
    let ring = app.switchboard.ring(member, tablet, tablet_name.clone());
    let id = ring.id();
    tracing::info!(call = id.get(), tablet = tablet.get(), "a call rings");
    let phones = app.phones.ring(member, tablet, id);
    let answer = wait(&mut socket, ring).await;
    drop(phones);

    let (ending, talk_seconds) = match answer? {
        Err(ending) => (ending, None),
        Ok(wire) => {
            let answered_at = Timestamp::now();
            match talk(app, id, Side::Tablet, socket, wire).await? {
                Talk {
                    is_connected: false,
                    ..
                } => (CallEnding::Unconnected, None),
                Talk { has_other_left, .. } => {
                    let ending = if has_other_left {
                        CallEnding::FamilyHungUp
                    } else {
                        CallEnding::TabletHungUp
                    };
                    (ending, Some(seconds_since(answered_at)))
                }
            }
        }
    };
    tracing::info!(call = id.get(), ?ending, talk_seconds, "a call is over");
    let call = PastCall {
        tablet,
        tablet_name,
        contact: contact.draft.name,
        rang_at,
        talk_seconds,
        ending,
    };
    app.store.add_past_call(&call).await?;
    app.past_calls.send_replace(());
    Ok(())
}

/// Waits for an answer while the tablet does.
async fn wait(socket: &mut WebSocket, mut ring: Ring) -> anyhow::Result<Result<Wire, CallEnding>> {
    let mut heartbeat = time::interval(HEARTBEAT_INTERVAL);
    let end = time::sleep(RINGING_TIME);
    tokio::pin!(end);
    let ending = loop {
        let is_there = tokio::select! {
            answer = ring.answer() => match answer {
                Answer::Accepted(wire) => return Ok(Ok(wire)),
                Answer::Declined => break CallEnding::Declined,
                Answer::Replaced => break CallEnding::Abandoned,
            },
            () = &mut end => break CallEnding::Unanswered,
            _ = heartbeat.tick() => send(socket, &CallUpdate::Heartbeat).await?,
            message = socket.recv() => {
                !matches!(message, Some(Ok(Message::Close(_)) | Err(_)) | None)
            }
        };
        if !is_there {
            return Ok(Err(CallEnding::Abandoned));
        }
    };
    send(socket, &CallUpdate::Unanswered).await?;
    Ok(Err(ending))
}

/// Passes each side's signals to the other, until one of them leaves.
async fn talk(
    app: &App,
    id: CallId,
    side: Side,
    mut socket: WebSocket,
    mut wire: Wire,
) -> anyhow::Result<Talk> {
    let answered = CallUpdate::Answered(app.ice_servers().await);
    let mut is_there = send(&mut socket, &answered).await?;
    let mut heartbeat = time::interval(HEARTBEAT_INTERVAL);
    let mut talk = Talk {
        is_connected: false,
        has_other_left: false,
    };
    while is_there {
        is_there = tokio::select! {
            signal = wire.receive() => match signal {
                Some(signal) => send(&mut socket, &CallUpdate::Signal(signal)).await?,
                None => {
                    talk.has_other_left = true;
                    false
                }
            },
            _ = heartbeat.tick() => send(&mut socket, &CallUpdate::Heartbeat).await?,
            message = socket.recv() => match message {
                Some(Ok(Message::Text(text))) => match serde_json::from_str(&text)? {
                    CallMessage::Signal(signal) => wire.send(signal),
                    CallMessage::Route(report) => {
                        talk.is_connected |= report.is_connected;
                        log_route(id, side, &report);
                        true
                    }
                },
                Some(Ok(Message::Close(_)) | Err(_)) | None => false,
                Some(Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_))) => true,
            },
        };
    }
    Ok(talk)
}

/// Returns `false` when the page is gone.
async fn send(socket: &mut WebSocket, update: &CallUpdate) -> anyhow::Result<bool> {
    let text = serde_json::to_string(update)?;
    Ok(socket.send(Message::Text(text.into())).await.is_ok())
}

/// Says which way a call goes, and what each side could offer, which tells why.
fn log_route(id: CallId, side: Side, report: &RouteReport) {
    let (call, offered) = (id.get(), &report.offered);
    match report.route {
        None if report.is_connected => {
            tracing::info!(
                call,
                ?side,
                ?offered,
                "a side is connected, in a way that it does not say"
            );
        }
        None => tracing::warn!(call, ?side, ?offered, "a side does not reach the other"),
        Some(route) => {
            let way = if route.is_relayed() {
                "relay"
            } else {
                "direct"
            };
            let (own, other, transport) = (route.own, route.other, route.transport);
            tracing::info!(
                call,
                ?side,
                way,
                ?own,
                ?other,
                ?transport,
                ?offered,
                "a side is connected"
            );
        }
    }
}

fn log_failure(result: anyhow::Result<()>) {
    if let Err(error) = result {
        tracing::warn!("a call stopped: {error:#}");
    }
}

fn seconds_since(start: Timestamp) -> u32 {
    let length = Timestamp::now()
        .duration_since(start)
        .max(SignedDuration::ZERO);
    u32::try_from(length.as_secs()).unwrap_or(u32::MAX)
}
