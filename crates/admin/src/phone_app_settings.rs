use dioxus::prelude::*;
use family_tablet_model::AppVersion;

use crate::phone_app::{self, AppMessage};

/// The first app that knows `AppMessage::SearchUpdate`.
pub const FIRST_WITH_UPDATE_SEARCH: AppVersion = AppVersion::new(0, 2, 4);

/// In the Android app: the way back to what makes the phone ring, its version, and its updates.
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
                p { class: "hint", "Pour revoir les autorisations et faire un appel d’essai." }
            }
            button { onclick: move |_| phone_app::tell(AppMessage::CheckRinging), "Vérifier la sonnerie" }
        }
        section { class: "setting",
            div {
                h2 { "Application de ce téléphone" }
                p { class: "hint", "Version {version}. Elle se met à jour toute seule, une fois par jour." }
            }
            if version >= FIRST_WITH_UPDATE_SEARCH {
                button { onclick: move |_| phone_app::tell(AppMessage::SearchUpdate), "Rechercher une mise à jour" }
            }
        }
    }
}
