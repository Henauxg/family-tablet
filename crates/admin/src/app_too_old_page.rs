use dioxus::prelude::*;

use crate::invitation_page::GuideBrand;
use crate::phone_app::{self, AppMessage};

/// The app covers this page with a button that updates it. An older app only shows the page, and
/// cannot download a file from it.
#[component]
pub fn AppTooOldPage() -> Element {
    use_hook(|| phone_app::tell(AppMessage::UpdateNeeded));
    let address = use_hook(|| {
        let origin = web_sys::window().and_then(|window| window.location().origin().ok());
        origin.unwrap_or_default()
    });
    rsx! {
        main { class: "guide",
            GuideBrand {}
            h1 { "Mettez à jour l’application" }
            div { class: "card",
                p { "Cette version de l’application est trop ancienne." }
                p { "Ouvrez " b { "{address}" } " dans le navigateur de ce téléphone. Dans les réglages, touchez «\u{a0}Télécharger\u{a0}», puis ouvrez le fichier." }
            }
        }
    }
}
