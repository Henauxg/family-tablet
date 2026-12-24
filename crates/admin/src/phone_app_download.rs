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
    let link = link_to_app();
    rsx! {
        section { class: "setting",
            div {
                h2 { "Application pour téléphone Android" }
                p { class: "hint", "Le téléphone sonne quand la tablette vous appelle, même s’il est verrouillé." }
                if link.is_some() {
                    p { class: "hint", "Installez le fichier, puis revenez ici pour ouvrir l’application : elle recevra l’adresse du serveur." }
                }
            }
            div { class: "actions",
                a { class: "link-button", href: paths::PHONE_APP_FILE, download: true, "Télécharger" }
                if let Some(link) = link {
                    a { class: "link-button", href: link, "Ouvrir l’application" }
                }
            }
        }
    }
}

/// Gives the app this server's address: see `MainActivity.kt`. Only an Android phone can open it.
fn link_to_app() -> Option<String> {
    let window = web_sys::window()?;
    let is_android = window.navigator().user_agent().ok()?.contains("Android");
    let origin = window.location().origin().ok()?;
    is_android.then(|| format!("familytablet:{origin}"))
}
