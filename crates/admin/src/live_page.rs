use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use dioxus::prelude::*;
use family_tablet_link::Link;
use family_tablet_model::{LiveTablet, TabletReport, TabletStatus, paths};
use family_tablet_screen::{Call, Schedule, TabletScreen, french, sample};
use gloo_timers::future::TimeoutFuture;

use crate::api::{self, ApiError};
use crate::app::{Session, note_error};

const RETRY_MILLISECONDS: u32 = 3_000;
const CHECK_MILLISECONDS: u32 = 1_000;
/// The server speaks every 5 seconds. A view older than this is not live.
const MAX_SILENCE: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LinkState {
    Connecting,
    Connected,
    Lost,
}

/// Each tablet's screen, as it is now. It updates and connects again by itself.
#[component]
pub fn LivePage() -> Element {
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

    let is_lost = state() == LinkState::Lost;
    rsx! {
        if is_lost {
            p { class: "problem", role: "alert",
                "Le serveur ne répond pas. Nouvel essai en cours…"
            }
        }
        match tablets() {
            None if is_lost => rsx! {},
            None => rsx! { p { class: "hint", "Connexion…" } },
            Some(tablets) if tablets.is_empty() => rsx! {
                p { class: "hint", "Aucune tablette n’est connectée. Ajoutez-en une dans « Tablettes »." }
            },
            Some(tablets) => rsx! {
                div { class: "live",
                    for tablet in tablets {
                        LiveView { key: "{tablet.id.get()}", tablet, is_lost }
                    }
                }
            },
        }
    }
}

#[component]
fn LiveView(tablet: LiveTablet, is_lost: bool) -> Element {
    let (class, sentence, report) = match tablet.status {
        TabletStatus::NeverSeen => ("offline", "Pas encore vue".to_owned(), None),
        TabletStatus::Offline { since, last } => {
            let sentence = format!("Hors ligne depuis : {}", local_moment(since));
            ("offline", sentence, Some(last))
        }
        TabletStatus::Online(last) if is_lost => {
            ("offline", "Dernier écran connu".to_owned(), Some(last))
        }
        TabletStatus::Online(report) => ("online", "En direct".to_owned(), Some(report)),
    };
    rsx! {
        section { class: "live-tablet {class}",
            header {
                h2 { "Tablette {tablet.id.get()}" }
                p { class: "status", "{sentence}" }
            }
            if let Some(report) = report {
                div { class: "preview-screen", "inert": "true", ReportedScreen { report } }
            }
        }
    }
}

#[component]
fn ReportedScreen(report: TabletReport) -> Element {
    let call = report
        .call
        .as_ref()
        .and_then(|call| Call::from_report(call, &sample::contacts()));
    rsx! {
        TabletScreen {
            now: report.time,
            schedule: Schedule::from_report(&report),
            call,
            on_call: |_| {},
            on_end: |()| {},
        }
    }
}

fn local_moment(time: DateTime<Utc>) -> String {
    let time = time.with_timezone(&Local).naive_local();
    french::moment(time, Local::now().date_naive())
}
