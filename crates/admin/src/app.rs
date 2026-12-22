use dioxus::prelude::*;
use family_tablet_model::Member;

use crate::api::{self, ApiError};
use crate::call_desk::CallDesk;
use crate::contacts_page::ContactsPage;
use crate::events_page::EventsPage;
use crate::live_page::LivePage;
use crate::photos_page::PhotosPage;
use crate::settings_page::SettingsPage;
use crate::sign_in_page::SignInPage;
use crate::tablets_page::TabletsPage;

const STYLE: Asset = asset!("/assets/admin.css");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Session {
    Loading,
    SignedOut,
    SignedIn(Member),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Live,
    Events,
    Photos,
    Contacts,
    Settings,
    Tablets,
}

impl Page {
    const ALL: [Self; 6] = [
        Self::Live,
        Self::Events,
        Self::Photos,
        Self::Contacts,
        Self::Settings,
        Self::Tablets,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Live => "En direct",
            Self::Events => "Messages et agenda",
            Self::Photos => "Photos",
            Self::Contacts => "Contacts",
            Self::Settings => "Réglages",
            Self::Tablets => "Tablettes",
        }
    }
}

/// Goes back to the sign-in page when `error` says the session ended.
pub fn note_error(mut session: Signal<Session>, error: ApiError) -> &'static str {
    if error == ApiError::SignedOut {
        session.set(Session::SignedOut);
    }
    error.message()
}

#[component]
pub fn App() -> Element {
    let mut session = use_context_provider(|| Signal::new(Session::Loading));
    use_future(move || async move {
        session.set(
            api::current_member()
                .await
                .map_or(Session::SignedOut, Session::SignedIn),
        );
    });

    rsx! {
        document::Stylesheet { href: STYLE }
        match session() {
            Session::Loading => rsx! { p { class: "loading", "Chargement…" } },
            Session::SignedOut => rsx! { SignInPage {} },
            Session::SignedIn(member) => rsx! { SignedInApp { member } },
        }
    }
}

#[component]
fn SignedInApp(member: Member) -> Element {
    let mut session: Signal<Session> = use_context();
    let mut page = use_signal(|| Page::Live);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let sign_out = move |_| async move {
        match api::sign_out().await {
            Ok(()) => session.set(Session::SignedOut),
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        header { class: "top",
            nav {
                for link in Page::ALL {
                    button {
                        key: "{link.title()}",
                        "aria-current": if link == page() { "page" },
                        onclick: move |_| page.set(link),
                        "{link.title()}"
                    }
                }
            }
            div { class: "account",
                span { "{member.name}" }
                button { onclick: sign_out, "Se déconnecter" }
            }
        }
        CallDesk {}
        main { class: "admin",
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
            match page() {
                Page::Events => rsx! { EventsPage { member: member.clone() } },
                Page::Live => rsx! { LivePage {} },
                Page::Photos => rsx! { PhotosPage {} },
                Page::Contacts => rsx! { ContactsPage {} },
                Page::Settings => rsx! { SettingsPage {} },
                Page::Tablets => rsx! { TabletsPage {} },
            }
        }
    }
}
