use std::time::Duration;

use dioxus::prelude::*;
use family_tablet_link::Link;
use gloo_timers::future::TimeoutFuture;
use serde::de::DeserializeOwned;

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};

const RETRY_MILLISECONDS: u32 = 3_000;
const CHECK_MILLISECONDS: u32 = 1_000;
/// The server speaks every 5 seconds. What is older than this is not live.
const MAX_SILENCE: Duration = Duration::from_secs(12);

/// Gives `on_update` what the server sends on `path` while the component is shown, or `None` when
/// the connection is lost. It connects again by itself.
pub fn use_feed<T: DeserializeOwned + 'static>(
    path: &'static str,
    on_update: impl FnMut(Option<T>) + Copy + 'static,
) {
    let session: Signal<Session> = use_context();
    use_future(move || follow(path, session, on_update));
}

async fn follow<T: DeserializeOwned>(
    path: &str,
    session: Signal<Session>,
    mut on_update: impl FnMut(Option<T>),
) {
    loop {
        if let Ok(mut link) = Link::open(path, MAX_SILENCE) {
            while let Ok(update) = link.receive(CHECK_MILLISECONDS).await {
                if update.is_some() {
                    on_update(update);
                }
            }
        }
        on_update(None);
        // A socket does not say why it closed.
        if let Err(error @ (ApiError::SignedOut | ApiError::AppTooOld)) =
            api::current_member().await
        {
            note_error(session, error);
            return;
        }
        TimeoutFuture::new(RETRY_MILLISECONDS).await;
    }
}
