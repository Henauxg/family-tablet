use dioxus::prelude::*;
use family_tablet_model::{PhotoInterval, TabletSettings};

use crate::saved_settings::{SaveOutcome, use_saved_settings};

const CHOICES: [(u32, &str); 7] = [
    (30, "30 secondes"),
    (60, "1 minute"),
    (5 * 60, "5 minutes"),
    (15 * 60, "15 minutes"),
    (60 * 60, "1 heure"),
    (6 * 60 * 60, "6 heures"),
    (24 * 60 * 60, "1 jour"),
];

#[component]
pub fn PhotoIntervalChoice() -> Element {
    let saved = use_saved_settings();
    rsx! {
        div { class: "interval",
            if let Some(settings) = saved.current() {
                label { r#for: "interval", "Chaque photo reste" }
                select {
                    id: "interval",
                    onchange: move |event: FormEvent| async move {
                        let seconds = event.value().parse().ok();
                        let interval = seconds.and_then(|seconds| PhotoInterval::try_from_seconds(seconds).ok());
                        if let Some(photo_interval) = interval {
                            saved.save(TabletSettings { photo_interval, ..settings }).await;
                        }
                    },
                    for (seconds, name) in CHOICES {
                        option {
                            key: "{seconds}",
                            value: "{seconds}",
                            selected: seconds == settings.photo_interval.seconds(),
                            "{name}"
                        }
                    }
                }
            }
            SaveOutcome { saved }
        }
    }
}
