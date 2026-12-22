use dioxus::prelude::*;
use family_tablet_model::{TabletState, TabletUpdate, paths};
use futures_util::StreamExt;
use futures_util::future::{self, Either};
use gloo_net::http::Request;
use gloo_net::websocket::Message;
use gloo_net::websocket::futures::WebSocket;
use gloo_timers::future::TimeoutFuture;

use crate::saved_state;

const RETRY_MILLISECONDS: u32 = 3_000;
/// The server sends a heartbeat every 10 seconds: after three missed ones, the connection is dead.
const SILENCE_MILLISECONDS: u32 = 30_000;
const UNAUTHORIZED: u16 = 401;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connection {
    Starting,
    /// The family has not connected this tablet, or has removed it.
    Unpaired,
    /// With the last known state, which stays on screen when the network is down.
    Paired(TabletState),
}

enum FetchError {
    Unpaired,
    Unreachable,
}

/// Keeps `connection` up to date, and connects again by itself, until the tablet is unpaired.
pub async fn follow(mut connection: Signal<Connection>) {
    loop {
        match fetch_state().await {
            Ok(state) => {
                show(connection, state);
                listen(connection).await;
            }
            Err(FetchError::Unpaired) => {
                saved_state::clear();
                connection.set(Connection::Unpaired);
                return;
            }
            Err(FetchError::Unreachable) => {}
        }
        TimeoutFuture::new(RETRY_MILLISECONDS).await;
    }
}

fn show(mut connection: Signal<Connection>, state: TabletState) {
    saved_state::save(&state);
    connection.set(Connection::Paired(state));
}

async fn fetch_state() -> Result<TabletState, FetchError> {
    let answer = Request::get(paths::TABLET_STATE)
        .send()
        .await
        .map_err(|_| FetchError::Unreachable)?;
    if answer.status() == UNAUTHORIZED {
        return Err(FetchError::Unpaired);
    }
    // An error page of the server or of a proxy is no state either.
    answer.json().await.map_err(|_| FetchError::Unreachable)
}

/// Shows each state the server sends, until the connection ends or goes silent.
async fn listen(connection: Signal<Connection>) {
    let Some(mut socket) = open_socket() else {
        return;
    };
    loop {
        let silence = TimeoutFuture::new(SILENCE_MILLISECONDS);
        let Either::Left((Some(Ok(Message::Text(text))), _)) =
            future::select(socket.next(), silence).await
        else {
            return;
        };
        match serde_json::from_str(&text) {
            Ok(TabletUpdate::State(state)) => show(connection, state),
            Ok(TabletUpdate::Heartbeat) => {}
            Err(_) => return,
        }
    }
}

fn open_socket() -> Option<WebSocket> {
    let location = web_sys::window()?.location();
    let scheme = if location.protocol().ok()? == "https:" {
        "wss"
    } else {
        "ws"
    };
    let host = location.host().ok()?;
    WebSocket::open(&format!("{scheme}://{host}{}", paths::TABLET_SOCKET)).ok()
}
