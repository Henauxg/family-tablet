//! A page's WebSocket to the server, which notices by itself when the connection is dead.

use std::time::Duration;

use futures_util::future::{self, Either};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use gloo_net::websocket::Message;
use gloo_net::websocket::futures::WebSocket;
use gloo_timers::future::TimeoutFuture;
use serde::Serialize;
use serde::de::DeserializeOwned;
use thiserror::Error;
use web_time::Instant;

pub struct Link {
    sink: SplitSink<WebSocket, Message>,
    stream: SplitStream<WebSocket>,
    last_heard: Instant,
    max_silence: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the connection is closed")]
pub struct LinkClosed;

impl Link {
    /// Opens a socket to `path` on the page's own server. After `max_silence` without a message, it
    /// counts as closed.
    pub fn open(path: &str, max_silence: Duration) -> Result<Self, LinkClosed> {
        let url = address(path).ok_or(LinkClosed)?;
        let (sink, stream) = WebSocket::open(&url).map_err(|_| LinkClosed)?.split();
        Ok(Self {
            sink,
            stream,
            last_heard: Instant::now(),
            max_silence,
        })
    }

    /// The next message, or `None` when none comes within `patience_milliseconds`.
    pub async fn receive<T: DeserializeOwned>(
        &mut self,
        patience_milliseconds: u32,
    ) -> Result<Option<T>, LinkClosed> {
        let patience = TimeoutFuture::new(patience_milliseconds);
        match future::select(self.stream.next(), patience).await {
            Either::Left((Some(Ok(Message::Text(text))), _)) => {
                self.last_heard = Instant::now();
                serde_json::from_str(&text)
                    .map(Some)
                    .map_err(|_| LinkClosed)
            }
            Either::Left(_) => Err(LinkClosed),
            Either::Right(_) if self.last_heard.elapsed() > self.max_silence => Err(LinkClosed),
            Either::Right(_) => Ok(None),
        }
    }

    pub async fn send(&mut self, message: &impl Serialize) -> Result<(), LinkClosed> {
        let text = serde_json::to_string(message).map_err(|_| LinkClosed)?;
        self.sink
            .send(Message::Text(text))
            .await
            .map_err(|_| LinkClosed)
    }
}

fn address(path: &str) -> Option<String> {
    let location = web_sys::window()?.location();
    let scheme = if location.protocol().ok()? == "https:" {
        "wss"
    } else {
        "ws"
    };
    Some(format!("{scheme}://{}{path}", location.host().ok()?))
}
