use dioxus::prelude::*;
use family_tablet_model::{NightCalls, TabletSettings};

use crate::saved_settings::{SaveOutcome, use_saved_settings};

#[component]
pub fn SettingsPage() -> Element {
    let saved = use_saved_settings();
    rsx! {
        section { class: "card settings",
            h2 { "Réglages de la tablette" }
            if let Some(settings) = saved.current() {
                label { class: "switch",
                    input {
                        r#type: "checkbox",
                        checked: settings.night_calls == NightCalls::Allowed,
                        onchange: move |event: FormEvent| {
                            let night_calls = if event.checked() { NightCalls::Allowed } else { NightCalls::Hidden };
                            saved.save(TabletSettings { night_calls, ..settings })
                        },
                    }
                    "Permettre d’appeler la nuit"
                }
                p { class: "hint", "Sinon, l’écran de nuit montre l’heure, sans bouton d’appel." }
            }
            SaveOutcome { saved }
        }
    }
}
