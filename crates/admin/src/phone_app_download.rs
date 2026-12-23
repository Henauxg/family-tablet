use dioxus::prelude::*;
use family_tablet_model::paths;

use crate::{api, phone_app};

/// Gives the Android app, when the server has it and the page is not already in it.
#[component]
pub fn PhoneAppDownload() -> Element {
    // Without an answer, there is nothing to offer.
    let is_offered =
        use_resource(async || !phone_app::is_present() && api::phone_app().await.is_ok());
    if is_offered() != Some(true) {
        return rsx! {};
    }
    rsx! {
        section { class: "setting",
            div {
                h2 { "Application pour téléphone Android" }
                p { class: "hint", "Le téléphone sonne quand la tablette vous appelle, même s’il est verrouillé." }
            }
            a { class: "link-button", href: paths::PHONE_APP_FILE, download: true, "Télécharger" }
        }
    }
}
