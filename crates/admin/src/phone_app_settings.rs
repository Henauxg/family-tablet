use dioxus::prelude::*;
use family_tablet_model::AppVersion;

use crate::phone_app::{self, AppMessage};
use crate::texts::AdminTexts;

/// The first app that knows `AppMessage::SearchUpdate`.
pub const FIRST_WITH_UPDATE_SEARCH: AppVersion = AppVersion::new(0, 2, 4);

/// In the Android app: the way back to what makes the phone ring, its version, and its updates.
#[component]
pub fn PhoneAppSettings() -> Element {
    let texts = &AdminTexts::of_reader().phone_app;
    // An app that does not give its version cannot check the ringing either.
    let Some(version) = use_hook(phone_app::version) else {
        return rsx! {};
    };
    rsx! {
        section { class: "setting",
            div {
                h2 { {texts.ringing} }
                p { class: "hint", {texts.ringing_hint} }
            }
            button { onclick: move |_| phone_app::tell(AppMessage::CheckRinging), {texts.check_ringing} }
        }
        section { class: "setting",
            div {
                h2 { {texts.app} }
                p { class: "hint", {(texts.version)(version)} }
            }
            if version >= FIRST_WITH_UPDATE_SEARCH {
                button { onclick: move |_| phone_app::tell(AppMessage::SearchUpdate), {texts.search_update} }
            }
        }
    }
}
