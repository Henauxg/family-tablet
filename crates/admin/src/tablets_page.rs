use chrono::Local;
use dioxus::prelude::*;
use family_tablet_model::{PairingCode, Tablet, TabletId, paths};
use family_tablet_screen::french;
use gloo_timers::future::TimeoutFuture;

use crate::api;
use crate::app::{Session, note_error};

/// A tablet that connects appears in the list by itself.
const REFRESH_MILLISECONDS: u32 = 3_000;

#[component]
pub fn TabletsPage() -> Element {
    let session: Signal<Session> = use_context();
    let mut tablets: Signal<Option<Vec<Tablet>>> = use_signal(|| None);
    let mut code: Signal<Option<PairingCode>> = use_signal(|| None);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    let load = move || async move {
        match api::tablets().await {
            Ok(list) => tablets.set(Some(list)),
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    use_future(move || async move {
        loop {
            load().await;
            TimeoutFuture::new(REFRESH_MILLISECONDS).await;
        }
    });

    let create_code = move |_| async move {
        match api::create_pairing_code().await {
            Ok(new_code) => {
                code.set(Some(new_code));
                problem.set(None);
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    let on_remove = move |id: TabletId| async move {
        match api::remove_tablet(id).await {
            Ok(()) => load().await,
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        section { class: "card",
            h2 { "Connecter une tablette" }
            p {
                "Sur la tablette, ouvrez cette page à l’adresse "
                code { "{paths::TABLET_PAGE}" }
                ", puis tapez le code."
            }
            if let Some(code) = code() {
                p { class: "code", "{code.code}" }
                p { class: "hint", "Il sert une seule fois, dans les 10 minutes." }
            }
            div { class: "actions",
                button { class: "primary", onclick: create_code, "Obtenir un code" }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
        }
        if let Some(tablets) = tablets() {
            section { class: "events",
                h2 { "Tablettes connectées" }
                if tablets.is_empty() {
                    p { class: "hint", "Aucune tablette pour l’instant." }
                }
                for tablet in tablets {
                    TabletRow { key: "{tablet.id.get()}", tablet, on_remove }
                }
            }
        }
    }
}

#[component]
fn TabletRow(tablet: Tablet, on_remove: EventHandler<TabletId>) -> Element {
    let mut is_confirming = use_signal(|| false);
    let paired_at = tablet.paired_at.with_timezone(&Local).naive_local();
    let since = french::moment(paired_at, Local::now().date_naive());
    rsx! {
        article { class: "card event",
            div {
                h3 { "Tablette {tablet.id.get()}" }
                p { class: "hint", "Connectée depuis : {since}" }
            }
            div { class: "actions",
                if is_confirming() {
                    button { class: "danger", onclick: move |_| on_remove.call(tablet.id), "Déconnecter pour de bon" }
                    button { onclick: move |_| is_confirming.set(false), "Garder" }
                } else {
                    button { onclick: move |_| is_confirming.set(true), "Déconnecter" }
                }
            }
        }
    }
}
