use dioxus::prelude::*;
use family_tablet_model::paths;

use crate::device::Device;
use crate::open_app_button::OpenAppButton;
use crate::texts::AdminTexts;
use crate::{api, phone_app};

/// Gives the Android app, when the server has it and the page is not already in it.
#[component]
pub fn PhoneAppDownload() -> Element {
    let texts = AdminTexts::of_reader();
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
                h2 { {texts.phone_app.download} }
                p { class: "hint", {texts.phone_app.download_rings} }
                p { class: "hint", {texts.phone_app.download_hint} }
            }
            div { class: "actions",
                a { class: "link-button", href: paths::PHONE_APP_INSTALLER, download: true, {texts.common.download} }
                if is_android {
                    OpenAppButton {}
                }
            }
        }
    }
}
