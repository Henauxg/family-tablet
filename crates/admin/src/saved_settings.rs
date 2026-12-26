use dioxus::prelude::*;
use family_tablet_model::TabletSettings;

use crate::api;
use crate::app::{Session, note_error};
use crate::texts::AdminTexts;

/// The tablet's settings on a page that changes some of them. Each choice is saved at once.
#[derive(Clone, Copy, PartialEq)]
pub struct SavedSettings {
    session: Signal<Session>,
    settings: Signal<Option<TabletSettings>>,
    outcome: Signal<Option<Result<(), &'static str>>>,
}

impl SavedSettings {
    pub fn current(self) -> Option<TabletSettings> {
        (self.settings)()
    }

    pub async fn save(mut self, changed: TabletSettings) {
        self.settings.set(Some(changed));
        self.outcome.set(None);
        match api::set_settings(changed).await {
            Ok(()) => self.outcome.set(Some(Ok(()))),
            Err(error) => {
                // The page must not show a choice that the server does not have.
                self.settings.set(None);
                self.load().await;
                self.outcome.set(Some(Err(note_error(self.session, error))));
            }
        }
    }

    async fn load(mut self) {
        match api::settings().await {
            Ok(current) => self.settings.set(Some(current)),
            Err(error) => self.outcome.set(Some(Err(note_error(self.session, error)))),
        }
    }
}

pub fn use_saved_settings() -> SavedSettings {
    let saved = SavedSettings {
        session: use_context(),
        settings: use_signal(|| None),
        outcome: use_signal(|| None),
    };
    use_future(move || saved.load());
    saved
}

/// Says how the last save went.
#[component]
pub fn SaveOutcome(saved: SavedSettings) -> Element {
    match (saved.outcome)() {
        Some(Ok(())) => {
            rsx! { p { class: "sentence", role: "status", {AdminTexts::of_reader().common.saved} } }
        }
        Some(Err(problem)) => rsx! { p { class: "problem", role: "alert", "{problem}" } },
        None => rsx! {},
    }
}
