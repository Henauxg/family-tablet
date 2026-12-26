use dioxus::prelude::*;
use family_tablet_model::{InvitedContact, Welcome, paths};

use crate::api;
use crate::device::Device;
use crate::invitation_page::{self, GuideBrand};
use crate::open_app_button::OpenAppButton;
use crate::steps::Steps;
use crate::texts::AdminTexts;

/// What comes after the password: the app on an Android phone, or what to expect without it.
#[component]
pub fn WelcomePage(welcome: Welcome) -> Element {
    let texts = AdminTexts::of_reader();
    let device = Device::current();
    let has_app =
        use_resource(
            move || async move { device == Device::Android && api::phone_app().await.is_ok() },
        );
    let note = (welcome.contact == InvitedContact::NoPlaceLeft).then(|| {
        rsx! {
            p { class: "card",
                {texts.welcome.no_place_left}
            }
        }
    });
    match has_app() {
        None => rsx! { p { role: "status", {texts.common.loading} } },
        Some(true) => rsx! { InstallApp { {note} } },
        Some(false) => rsx! { Ready { name: welcome.member.name, device, {note} } },
    }
}

#[component]
fn InstallApp(children: Element) -> Element {
    let texts = AdminTexts::of_reader();
    rsx! {
        Steps { current: 2, count: 3 }
        h1 { {texts.welcome.install_app} }
        p { {texts.welcome.app_rings} }
        {children}
        ol { class: "card how",
            li {
                a { class: "link-button primary", href: paths::PHONE_APP_INSTALLER, download: true, {texts.common.download} }
                p { class: "hint", {texts.welcome.for_you_only} }
            }
            li {
                p { {texts.welcome.open_file} }
                div { class: "drawn",
                    b { {texts.welcome.android.unknown_apps} }
                    p { "{texts.welcome.android.allow_source} " span { class: "switched-on", {texts.welcome.android.allowed} } }
                }
                div { class: "drawn",
                    b { {texts.welcome.android.install_question} }
                    p { class: "answer", span { {texts.welcome.android.install} } }
                }
            }
            li {
                p { {texts.welcome.touch_open} }
                div { class: "drawn",
                    b { {texts.welcome.android.installed} }
                    p { class: "answer", span { {texts.welcome.android.open} } }
                }
            }
        }
        p { class: "hint", {texts.welcome.already_installed} }
        OpenAppButton {}
        button { class: "plain", onclick: move |_| invitation_page::open_back_end(),
            {texts.welcome.without_app}
        }
    }
}

#[component]
fn Ready(name: String, device: Device, children: Element) -> Element {
    let texts = &AdminTexts::of_reader().welcome;
    // The person keeps this address: it must open the back-end.
    use_hook(|| invitation_page::set_address(invitation_page::BACK_END));
    rsx! {
        GuideBrand {}
        Steps { current: 2, count: 2 }
        h1 { {(texts.ready)(&name)} }
        {children}
        div { class: "card",
            p { b { {texts.keep_page} } }
            if device == Device::Iphone {
                p { {(texts.add_to_home_screen)()} }
            } else {
                p { {texts.add_to_favorites} }
            }
        }
        div { class: "card",
            p {
                b {
                    if device == Device::Iphone {
                        {texts.rings_when_open_on_iphone}
                    } else {
                        {texts.rings_when_open}
                    }
                }
            }
            p { class: "hint", {texts.always_works} }
        }
        button { class: "primary", onclick: move |_| invitation_page::open_back_end(), {texts.go_home} }
    }
}
