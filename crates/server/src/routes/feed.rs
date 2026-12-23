use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use jiff::Timestamp;
use serde::Serialize;
use tokio::sync::watch;
use tokio::time;

use crate::app::App;
use crate::secret::SecretHash;

/// Tells a page that the server is there.
const INTERVAL: Duration = Duration::from_secs(5);

/// Sends what `current` returns now, at each change and at each interval, until the page leaves or
/// the member's session ends.
pub async fn send<T, F>(
    app: &App,
    session: &SecretHash,
    mut socket: WebSocket,
    mut changes: watch::Receiver<()>,
    current: impl Fn() -> F,
) -> anyhow::Result<()>
where
    T: Serialize,
    F: Future<Output = anyhow::Result<T>>,
{
    let mut refresh = time::interval(INTERVAL);
    loop {
        tokio::select! {
            changed = changes.changed() => changed?,
            _ = refresh.tick() => {}
            message = socket.recv() => match message {
                Some(Ok(Message::Close(_)) | Err(_)) | None => return Ok(()),
                Some(Ok(_)) => continue,
            },
        }
        if app
            .store
            .session_member(session, Timestamp::now())
            .await?
            .is_none()
        {
            return Ok(());
        }
        let text = serde_json::to_string(&current().await?)?;
        if socket.send(Message::Text(text.into())).await.is_err() {
            return Ok(());
        }
    }
}
