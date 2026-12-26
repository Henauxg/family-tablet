use dioxus::prelude::*;
use family_tablet_model::SignInCode;

use crate::api;
use crate::app::{Session, note_error};
use crate::texts::AdminTexts;

/// Opens the Android app, already signed in: see `follow` in `MainActivity.kt`.
#[component]
pub fn OpenAppButton(class: Option<&'static str>) -> Element {
    let texts = &AdminTexts::of_reader().phone_app;
    let session: Signal<Session> = use_context();
    let mut problem: Signal<Option<&str>> = use_signal(|| None);

    // The code works for a few minutes only, so it is made at the last moment.
    let open = move |_| async move {
        match api::create_sign_in_code().await {
            Ok(given) => {
                problem.set(None);
                open_app(&given);
            }
            Err(error) => problem.set(Some(note_error(session, error))),
        }
    };
    rsx! {
        button { class, r#type: "button", onclick: open, {texts.open} }
        if let Some(problem) = problem() {
            p { class: "problem", role: "alert", "{problem}" }
        }
    }
}

fn open_app(code: &SignInCode) {
    let Some(location) = web_sys::window().map(|window| window.location()) else {
        return;
    };
    if let Ok(origin) = location.origin() {
        // Without the app, the browser stays on the page.
        let _ = location.set_href(&code.app_link(&origin));
    }
}
