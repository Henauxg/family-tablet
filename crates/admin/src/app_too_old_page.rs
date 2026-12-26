use dioxus::prelude::*;

use crate::invitation_page::GuideBrand;
use crate::phone_app::{self, AppMessage};
use crate::texts::AdminTexts;

/// The app covers this page with a button that updates it. An older app only shows the page, and
/// cannot download a file from it.
#[component]
pub fn AppTooOldPage() -> Element {
    let texts = &AdminTexts::of_reader().phone_app;
    use_hook(|| phone_app::tell(AppMessage::UpdateNeeded));
    let address = use_hook(|| {
        let origin = web_sys::window().and_then(|window| window.location().origin().ok());
        origin.unwrap_or_default()
    });
    rsx! {
        main { class: "guide",
            GuideBrand {}
            h1 { {texts.too_old} }
            div { class: "card",
                p { {texts.too_old_text} }
                p { {(texts.too_old_update)(&address)} }
            }
        }
    }
}
