use dioxus::prelude::*;
use family_tablet_model::{NightCalls, TabletSettings};

use crate::advanced_settings::AdvancedSettings;
use crate::paired_tablets::PairedTablets;
use crate::phone_app_download::PhoneAppDownload;
use crate::phone_app_settings::PhoneAppSettings;
use crate::saved_settings::{SaveOutcome, use_saved_settings};
use crate::unlock_help::UnlockHelp;

#[component]
pub fn SettingsPage(member_name: String, on_sign_out: EventHandler<()>) -> Element {
    let saved = use_saved_settings();
    rsx! {
        header { class: "page-head", h1 { "Réglages" } }
        div { class: "card settings",
            if let Some(settings) = saved.current() {
                section { class: "setting",
                    div {
                        label { r#for: "night-calls", "Permettre d’appeler la nuit" }
                        p { class: "hint", id: "night-calls-hint",
                            "Sinon, l’écran de nuit montre l’heure, sans bouton d’appel."
                        }
                    }
                    input {
                        id: "night-calls",
                        class: "switch",
                        r#type: "checkbox",
                        role: "switch",
                        "aria-describedby": "night-calls-hint",
                        checked: settings.night_calls == NightCalls::Allowed,
                        onchange: move |event: FormEvent| {
                            let night_calls = if event.checked() { NightCalls::Allowed } else { NightCalls::Hidden };
                            saved.save(TabletSettings { night_calls, ..settings })
                        },
                    }
                    SaveOutcome { saved }
                }
            } else {
                SaveOutcome { saved }
            }
            PairedTablets {}
            UnlockHelp {}
            PhoneAppDownload {}
            PhoneAppSettings {}
            section { class: "setting",
                div {
                    h2 { "{member_name}" }
                    p { class: "hint", "Votre compte" }
                }
                button { onclick: move |_| on_sign_out.call(()), "Se déconnecter" }
            }
            AdvancedSettings {}
        }
    }
}
