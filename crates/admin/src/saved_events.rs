use dioxus::prelude::*;
use family_tablet_model::{Event, EventId};
use gloo_timers::future::TimeoutFuture;

use crate::api;
use crate::app::{Session, note_error};

/// Another member's message appears by itself, and one that ends changes place.
const REFRESH_MILLISECONDS: u32 = 30_000;

/// The messages that the server has.
#[derive(Clone, Copy, PartialEq)]
pub struct SavedEvents {
    session: Signal<Session>,
    /// `None` until the server first answers.
    pub events: Signal<Option<Vec<Event>>>,
    pub problem: Signal<Option<&'static str>>,
}

impl SavedEvents {
    pub async fn load(mut self) {
        match api::events().await {
            Ok(list) => {
                self.events.set(Some(list));
                self.problem.set(None);
            }
            Err(error) => self.problem.set(Some(note_error(self.session, error))),
        }
    }

    /// Whether the server removed it.
    pub async fn remove(mut self, id: EventId) -> bool {
        match api::remove_event(id).await {
            Ok(()) => {
                self.load().await;
                true
            }
            Err(error) => {
                self.problem.set(Some(note_error(self.session, error)));
                false
            }
        }
    }
}

pub fn use_saved_events() -> SavedEvents {
    let saved = SavedEvents {
        session: use_context(),
        events: use_signal(|| None),
        problem: use_signal(|| None),
    };
    use_future(move || async move {
        loop {
            saved.load().await;
            TimeoutFuture::new(REFRESH_MILLISECONDS).await;
        }
    });
    saved
}
