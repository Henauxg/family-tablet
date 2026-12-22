use dioxus::prelude::*;
use family_tablet_model::{LiveTablet, PhotoId, TabletStatus, paths};

use crate::feed::use_feed;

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

pub fn use_live_tablets() -> LiveTablets {
    let mut tablets: Signal<Option<Vec<LiveTablet>>> = use_signal(|| None);
    let mut link = use_signal(|| LinkState::Connecting);
    use_feed(paths::LIVE_SOCKET, move |update| match update {
        Some(update) => {
            tablets.set(Some(update));
            link.set(LinkState::Connected);
        }
        None => link.set(LinkState::Lost),
    });
    LiveTablets { tablets, link }
}
