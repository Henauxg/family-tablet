use dioxus::prelude::*;
use family_tablet_model::{Event, Member};

use crate::api::{self, ApiError};
use crate::app_too_old_page::AppTooOldPage;
use crate::call_desk::CallDesk;
use crate::call_page::{self, CallPage};
use crate::contacts_page::ContactsPage;
use crate::events_page::EventsPage;
use crate::home_page::HomePage;
use crate::invitation_page::{self, InvitationPage};
use crate::page::Page;
use crate::phone_app::{self, AppMessage};
use crate::photos_page::PhotosPage;
use crate::settings_page::SettingsPage;
use crate::sidebar::Sidebar;
use crate::sign_in_page::SignInPage;
use crate::texts::AdminTexts;

/// The title in `Dioxus.toml` is the same.
pub const APP_NAME: &str = "Family Desk";
const STYLE: Asset = asset!("/assets/admin.css");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Session {
    Loading,
    SignedOut,
    /// The server refuses the phone app that shows this page.
    AppTooOld,
    SignedIn(Member),
}

/// Leaves the back-end when `error` says that the server no longer answers this session or app.
pub fn note_error(mut session: Signal<Session>, error: ApiError) -> &'static str {
    match error {
        ApiError::SignedOut => session.set(Session::SignedOut),
        ApiError::AppTooOld => session.set(Session::AppTooOld),
        ApiError::TooManyAttempts | ApiError::Refused | ApiError::Unreachable => {}
    }
    error.message()
}

#[component]
pub fn App() -> Element {
    let texts = &AdminTexts::of_reader().common;
    let mut session = use_context_provider(|| Signal::new(Session::Loading));
    use_future(move || async move {
        session.set(match api::current_member().await {
            Ok(member) => Session::SignedIn(member),
            Err(ApiError::AppTooOld) => Session::AppTooOld,
            Err(_) => Session::SignedOut,
        });
    });

    use_effect(move || {
        if let Session::SignedIn(_) = *session.read() {
            phone_app::tell(AppMessage::SignedIn);
        }
    });
    let wanted_call = use_hook(call_page::wanted_call);
    let wanted_invitation = use_hook(invitation_page::wanted_invitation);
    if let Some(wanted) = wanted_invitation {
        return rsx! {
            document::Stylesheet { href: STYLE }
            InvitationPage { wanted }
        };
    }

    rsx! {
        document::Stylesheet { href: STYLE }
        match session() {
            Session::Loading => rsx! { p { class: "loading", {texts.loading} } },
            Session::SignedOut => rsx! { SignInPage {} },
            Session::AppTooOld => rsx! { AppTooOldPage {} },
            Session::SignedIn(member) => match wanted_call {
                Some(wanted) => rsx! { CallPage { wanted } },
                None => rsx! { SignedInApp { member } },
            },
        }
    }
}

#[component]
fn SignedInApp(member: Member) -> Element {
    let mut session: Signal<Session> = use_context();
    let mut page = use_signal(|| Page::Home);
    let mut edited: Signal<Option<Event>> = use_signal(|| None);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let mut open = move |next: Page| {
        page.set(next);
        scroll_to_top();
    };
    let on_open = move |next: Page| {
        edited.set(None);
        open(next);
    };
    let on_edit = move |event: Event| {
        edited.set(Some(event));
        open(Page::Events);
    };
    let on_sign_out = move |()| async move {
        match api::sign_out().await {
            Ok(()) => session.set(Session::SignedOut),
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        div { class: "shell",
            Sidebar { current: page(), member_name: member.name.clone(), on_open, on_sign_out }
            main {
                if let Some(problem) = problem() {
                    p { class: "problem", role: "alert", "{problem}" }
                }
                match page() {
                    Page::Home => rsx! { HomePage { on_open, on_edit } },
                    Page::Events => rsx! { EventsPage { member: member.clone(), edited } },
                    Page::Photos => rsx! { PhotosPage {} },
                    Page::Contacts => rsx! { ContactsPage {} },
                    Page::Settings => rsx! { SettingsPage { member_name: member.name.clone(), on_sign_out } },
                }
            }
        }
        CallDesk {}
    }
}

fn scroll_to_top() {
    if let Some(window) = web_sys::window() {
        window.scroll_to_with_x_and_y(0.0, 0.0);
    }
}
