use dioxus::prelude::*;
use family_tablet_model::{CallCamera, NightCalls, TabletSettings};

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
                label { class: "switch",
                    input {
                        r#type: "checkbox",
                        checked: settings.call_camera == CallCamera::On,
                        onchange: move |event: FormEvent| {
                            let call_camera = if event.checked() { CallCamera::On } else { CallCamera::Off };
                            saved.save(TabletSettings { call_camera, ..settings })
                        },
                    }
                    "Voir la personne pendant ses appels"
                }
                p { class: "hint",
                    "La caméra de la tablette s’allume quand quelqu’un répond, et l’écran indique « Marie te voit ». Le navigateur de la tablette doit autoriser la caméra : il le demande quand on connecte la tablette."
                }
            }
            SaveOutcome { saved }
        }
    }
}
