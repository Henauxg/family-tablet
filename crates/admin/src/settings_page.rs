use dioxus::prelude::*;
use family_tablet_model::{NightCalls, PhotoInterval, TabletSettings};

use crate::api;
use crate::app::{Session, note_error};

const PHOTO_INTERVALS: [(u32, &str); 7] = [
    (30, "30 secondes"),
    (60, "1 minute"),
    (5 * 60, "5 minutes"),
    (15 * 60, "15 minutes"),
    (60 * 60, "1 heure"),
    (6 * 60 * 60, "6 heures"),
    (24 * 60 * 60, "1 jour"),
];

/// How the tablet behaves. Each choice is saved at once.
#[component]
pub fn SettingsPage() -> Element {
    let session: Signal<Session> = use_context();
    let mut settings: Signal<Option<TabletSettings>> = use_signal(|| None);
    let mut is_saved = use_signal(|| false);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let load = move || async move {
        match api::settings().await {
            Ok(current) => settings.set(Some(current)),
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    use_future(load);

    let save = move |changed: TabletSettings| async move {
        is_saved.set(false);
        problem.set(None);
        settings.set(Some(changed));
        match api::set_settings(changed).await {
            Ok(()) => is_saved.set(true),
            Err(error) => {
                // The page must not show a choice that the server does not have.
                settings.set(None);
                load().await;
                problem.set(Some(note_error(session, error)));
            }
        }
    };
    rsx! {
        section { class: "card settings",
            h2 { "Réglages de la tablette" }
            if let Some(settings) = settings() {
                label { r#for: "interval", "Chaque photo reste" }
                select {
                    id: "interval",
                    onchange: move |event: FormEvent| async move {
                        let seconds = event.value().parse().ok();
                        let interval = seconds.and_then(|seconds| PhotoInterval::try_from_seconds(seconds).ok());
                        if let Some(photo_interval) = interval {
                            save(TabletSettings { photo_interval, ..settings }).await;
                        }
                    },
                    for (seconds, name) in PHOTO_INTERVALS {
                        option {
                            key: "{seconds}",
                            value: "{seconds}",
                            selected: seconds == settings.photo_interval.seconds(),
                            "{name}"
                        }
                    }
                }
                label { class: "switch",
                    input {
                        r#type: "checkbox",
                        checked: settings.night_calls == NightCalls::Allowed,
                        onchange: move |event: FormEvent| {
                            let night_calls = if event.checked() { NightCalls::Allowed } else { NightCalls::Hidden };
                            save(TabletSettings { night_calls, ..settings })
                        },
                    }
                    "Permettre d’appeler la nuit"
                }
                p { class: "hint", "Sinon, l’écran de nuit montre l’heure, sans bouton d’appel." }
            }
            if is_saved() {
                p { class: "sentence", role: "status", "Enregistré." }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
        }
    }
}
