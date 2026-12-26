use dioxus::prelude::*;
use family_tablet_model::{InvitedContact, Welcome, paths};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

use crate::api::{self, ApiError};
use crate::app::APP_NAME;
use crate::icon::{Icon, Shape};
use crate::invitation_password::InvitationPassword;
use crate::texts::AdminTexts;
use crate::welcome_page::WelcomePage;

/// What follows the `#` once the password is chosen, instead of the code. A phone can load the page
/// again while the app installs: the page then goes on from there.
const PASSWORD_CHOSEN: &str = "installation";

pub const BACK_END: &str = "/";

/// What the page's address asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WantedInvitation {
    Password { code: String },
    Installation,
}

#[derive(Debug, Clone, PartialEq)]
enum Step {
    Loading,
    Password {
        name: String,
    },
    Welcome(Welcome),
    /// The code is wrong, old or used: the server does not say which.
    DeadLink,
    Problem(ApiError),
}

pub fn wanted_invitation() -> Option<WantedInvitation> {
    let location = web_sys::window()?.location();
    if location.pathname().ok()? != paths::INVITATION_PAGE {
        return None;
    }
    let hash = location.hash().unwrap_or_default();
    Some(match hash.trim_start_matches('#') {
        PASSWORD_CHOSEN => WantedInvitation::Installation,
        code => WantedInvitation::Password {
            code: code.to_owned(),
        },
    })
}

/// From an invitation's link to a phone that is ready to ring.
#[component]
pub fn InvitationPage(wanted: WantedInvitation) -> Element {
    let texts = &AdminTexts::of_reader().common;
    use_hook(reload_on_new_link);
    let mut step = use_signal(|| Step::Loading);
    let code = match &wanted {
        WantedInvitation::Password { code } => code.clone(),
        WantedInvitation::Installation => String::new(),
    };
    use_future(move || {
        let wanted = wanted.clone();
        async move { step.set(first_step(wanted).await) }
    });
    let on_welcome = move |welcome: Welcome| {
        // With the code, a page loaded again would say that the link is used.
        set_address(&format!("{}#{PASSWORD_CHOSEN}", paths::INVITATION_PAGE));
        step.set(Step::Welcome(welcome));
    };
    rsx! {
        main { class: "guide",
            match step() {
                Step::Loading => rsx! { p { role: "status", {texts.loading} } },
                Step::Password { name } => rsx! {
                    InvitationPassword {
                        name,
                        code,
                        on_welcome,
                        on_dead_link: move |()| step.set(Step::DeadLink),
                    }
                },
                Step::Welcome(welcome) => rsx! { WelcomePage { welcome } },
                Step::DeadLink => rsx! { DeadLink {} },
                Step::Problem(error) => rsx! {
                    GuideBrand {}
                    p { class: "problem", role: "alert", "{error.message()}" }
                },
            }
        }
    }
}

#[component]
pub fn GuideBrand() -> Element {
    rsx! {
        p { class: "brand",
            Icon { shape: Shape::Tablet }
            {APP_NAME}
        }
    }
}

#[component]
fn DeadLink() -> Element {
    let texts = AdminTexts::of_reader();
    rsx! {
        GuideBrand {}
        h1 { {texts.invitation.dead_link} }
        div { class: "card",
            p { {texts.invitation.dead_link_text} }
            p { {texts.invitation.ask_again} }
        }
        p { class: "hint", {texts.invitation.already_chosen} }
        button { onclick: move |_| open_back_end(), {texts.common.sign_in} }
    }
}

async fn first_step(wanted: WantedInvitation) -> Step {
    match wanted {
        WantedInvitation::Password { code } if code.is_empty() => Step::DeadLink,
        WantedInvitation::Password { code } => match api::invitation(code).await {
            Ok(invitation) => Step::Password {
                name: invitation.name,
            },
            Err(ApiError::SignedOut) => Step::DeadLink,
            Err(error) => Step::Problem(error),
        },
        WantedInvitation::Installation => match api::current_member().await {
            Ok(member) => Step::Welcome(Welcome {
                member,
                contact: InvitedContact::NotAsked,
            }),
            Err(ApiError::SignedOut) => {
                open_back_end();
                Step::Loading
            }
            Err(error) => Step::Problem(error),
        },
    }
}

/// A link opened over another one changes only what follows the `#`: the browser keeps the page.
fn reload_on_new_link() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let location = window.location();
    let reload = Closure::once_into_js(move || {
        // It fails only for a page that may not reload itself.
        let _ = location.reload();
    });
    window.set_onhashchange(Some(reload.unchecked_ref()));
}

/// The back-end takes the place of this page.
pub fn open_back_end() {
    if let Some(window) = web_sys::window() {
        // It fails only for an address that is not valid.
        let _ = window.location().replace(BACK_END);
    }
}

/// Changes the address that the browser shows and keeps, and leaves the page as it is.
pub fn set_address(address: &str) {
    if let Some(history) = web_sys::window().and_then(|window| window.history().ok()) {
        // It fails only for an address of another site.
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(address));
    }
}
