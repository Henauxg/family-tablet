use dioxus::prelude::*;

use crate::phone_app::{self, AppMessage};

/// In the Android app: its version, and the way back to what makes the phone ring.
#[component]
pub fn PhoneAppSettings() -> Element {
    // An app that does not give its version cannot check the ringing either.
    let Some(version) = use_hook(phone_app::version) else {
        return rsx! {};
    };
    rsx! {
        section { class: "setting",
            div {
                h2 { "Sonnerie de ce téléphone" }
                p { class: "hint", "Version de l’application\u{a0}: {version}" }
            }
            button { onclick: move |_| phone_app::tell(AppMessage::CheckRinging), "Vérifier la sonnerie" }
        }
    }
}
