use dioxus::prelude::*;
use family_tablet_model::{PairingCode, Tablet, TabletId, TabletName, paths};
use family_tablet_screen::local_time;
use gloo_timers::future::TimeoutFuture;

use crate::api;
use crate::app::{Session, note_error};
use crate::tablet_title::tablet_title;
use crate::texts::AdminTexts;

/// A tablet that connects appears in the list by itself.
const REFRESH_MILLISECONDS: u32 = 3_000;

/// The settings that connect, name and disconnect the tablets.
#[component]
pub fn PairedTablets() -> Element {
    let texts = &AdminTexts::of_reader().tablets;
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
        for tablet in tablets().into_iter().flatten() {
            TabletRow { key: "{tablet.id.get()}", tablet, on_rename: move |()| load(), on_remove }
        }
        section { class: "setting",
            div {
                h2 { {texts.connect} }
                p { class: "hint",
                    {(texts.connect_hint)(paths::TABLET_PAGE)}
                }
                if let Some(code) = code() {
                    p { class: "code", "{code.code}" }
                    p { class: "hint", {texts.code_hint} }
                }
            }
            button { onclick: create_code, {texts.get_code} }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowMode {
    Shown,
    Renamed,
    AboutToGo,
}

#[component]
fn TabletRow(
    tablet: Tablet,
    on_rename: EventHandler<()>,
    on_remove: EventHandler<TabletId>,
) -> Element {
    let texts = AdminTexts::of_reader();
    let session: Signal<Session> = use_context();
    let mut mode = use_signal(|| RowMode::Shown);
    let mut name = use_signal(String::new);
    let mut problem: Signal<Option<&str>> = use_signal(|| None);
    let id = tablet.id;
    let title = tablet_title(id, tablet.name.as_ref());
    let current_name = tablet.name.map_or(String::new(), String::from);
    let paired_at = local_time::at(tablet.paired_at);
    let since = (texts.tablets.connected_since)(paired_at, local_time::now().date());

    let rename = move |event: FormEvent| async move {
        event.prevent_default();
        // An empty name gives the number back.
        let name = TabletName::try_new(&name.peek()).ok();
        match api::rename_tablet(id, name.as_ref()).await {
            Ok(()) => {
                problem.set(None);
                on_rename.call(());
                mode.set(RowMode::Shown);
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        section { class: "setting",
            if mode() == RowMode::Renamed {
                form { class: "rename", onsubmit: rename,
                    label { r#for: "tablet-{id.get()}", {texts.tablets.name} }
                    input {
                        id: "tablet-{id.get()}",
                        value: "{name}",
                        maxlength: TabletName::MAX_CHARACTERS as i64,
                        placeholder: texts.tablets.name_example,
                        autocomplete: "off",
                        oninput: move |event| name.set(event.value()),
                    }
                    div { class: "actions",
                        button { class: "primary", r#type: "submit", {texts.common.save} }
                        button { r#type: "button", onclick: move |_| mode.set(RowMode::Shown), {texts.common.cancel} }
                    }
                }
            } else {
                div {
                    h2 { "{title}" }
                    p { class: "hint", "{since}" }
                }
                div { class: "actions",
                    if mode() == RowMode::AboutToGo {
                        button { class: "danger", onclick: move |_| on_remove.call(id), {texts.tablets.disconnect} }
                        button { onclick: move |_| mode.set(RowMode::Shown), {texts.common.keep} }
                    } else {
                        button {
                            onclick: move |_| {
                                name.set(current_name.clone());
                                mode.set(RowMode::Renamed);
                            },
                            {texts.tablets.rename}
                        }
                        button { onclick: move |_| mode.set(RowMode::AboutToGo), {texts.tablets.disconnect} }
                    }
                }
            }
            if let Some(problem) = problem() {
                p { class: "problem", role: "alert", "{problem}" }
            }
        }
    }
}
