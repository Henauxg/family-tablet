use dioxus::prelude::*;
use family_tablet_model::paths;

use crate::device::Device;
use crate::open_app_button::OpenAppButton;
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
    let is_android = Device::current() == Device::Android;
    rsx! {
        section { class: "setting",
            div {
                h2 { "Application pour téléphone Android" }
                p { class: "hint", "Le téléphone sonne quand la tablette vous appelle, même s’il est verrouillé." }
                if is_android {
                    p { class: "hint", "Installez le fichier, puis revenez ici pour ouvrir l’application : vous y serez déjà connecté." }
                }
            }
            div { class: "actions",
                a { class: "link-button", href: paths::PHONE_APP_FILE, download: true, "Télécharger" }
                if is_android {
                    OpenAppButton {}
                }
            }
        }
    }
}
