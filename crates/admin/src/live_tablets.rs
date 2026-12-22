use std::time::Duration;

use dioxus::prelude::*;
use family_tablet_link::Link;
use family_tablet_model::{LiveTablet, PhotoId, TabletStatus, paths};
use gloo_timers::future::TimeoutFuture;

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};

const RETRY_MILLISECONDS: u32 = 3_000;
const CHECK_MILLISECONDS: u32 = 1_000;
/// The server speaks every 5 seconds. What is older than this is not live.
const MAX_SILENCE: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkState {
    Connecting,
    Connected,
    Lost,
}

/// What the tablets show, as they show it.
#[derive(Clone, Copy, PartialEq)]
pub struct LiveTablets {
    /// `None` until the server first answers. The last known ones once the link is lost.
    pub tablets: Signal<Option<Vec<LiveTablet>>>,
    pub link: Signal<LinkState>,
}

impl LiveTablets {
    pub fn is_on_screen(self, photo: PhotoId) -> bool {
        let shows = |tablet: &LiveTablet| match &tablet.status {
            TabletStatus::Online(report) => {
                report.photo.as_ref().is_some_and(|shown| shown.id == photo)
            }
            TabletStatus::NeverSeen | TabletStatus::Offline { .. } => false,
        };
        (self.link)() == LinkState::Connected && self.tablets.read().iter().flatten().any(shows)
    }
}

/// Follows the tablets while the component is shown, and connects again by itself.
pub fn use_live_tablets() -> LiveTablets {
    let session: Signal<Session> = use_context();
    let mut tablets: Signal<Option<Vec<LiveTablet>>> = use_signal(|| None);
    let mut state = use_signal(|| LinkState::Connecting);

    use_future(move || async move {
        loop {
            if let Ok(mut link) = Link::open(paths::LIVE_SOCKET, MAX_SILENCE) {
                while let Ok(update) = link.receive(CHECK_MILLISECONDS).await {
                    if let Some(update) = update {
                        tablets.set(Some(update));
                        state.set(LinkState::Connected);
                    }
                }
            }
            state.set(LinkState::Lost);
            // A socket does not say why it closed.
            if let Err(error @ ApiError::SignedOut) = api::current_member().await {
                note_error(session, error);
                return;
            }
            TimeoutFuture::new(RETRY_MILLISECONDS).await;
        }
    });
    LiveTablets {
        tablets,
        link: state,
    }
}
