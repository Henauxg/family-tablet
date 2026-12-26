use dioxus::prelude::*;
use family_tablet_model::{IncomingCall, paths};

use crate::answered_card::AnsweredCard;
use crate::app::{APP_NAME, Session, note_error};
use crate::feed::use_feed;
use crate::tablet_title::tablet_title;
use crate::texts::AdminTexts;
use crate::{api, phone_app};

const RING: Asset = asset!("/assets/ring.wav");

/// Rings when a tablet calls the member, whichever page is shown, and holds the call.
#[component]
pub fn CallDesk() -> Element {
    let texts = &AdminTexts::of_reader().calls;
    let session: Signal<Session> = use_context();
    let mut ringing: Signal<Vec<IncomingCall>> = use_signal(Vec::new);
    let mut answered: Signal<Option<IncomingCall>> = use_signal(|| None);
    use_feed(paths::CALLS, move |calls: Option<Vec<IncomingCall>>| {
        // The server sends the same list every 5 seconds: the ringing must not start again.
        let calls = calls.unwrap_or_default();
        if *ringing.peek() != calls {
            ringing.set(calls);
        }
    });

    let on_answer = move |call: IncomingCall| answered.set(Some(call));
    let on_decline = move |call: IncomingCall| async move {
        // When it fails, the call still rings, or has just stopped.
        if let Err(error) = api::decline_call(call.id).await {
            note_error(session, error);
        }
    };

    use_effect(move || {
        let calls = ringing.read();
        let caller = calls.first().filter(|_| answered.read().is_none());
        set_page_title(&caller.map_or_else(
            || APP_NAME.to_owned(),
            |call| {
                let title = tablet_title(call.tablet, call.tablet_name.as_ref());
                (texts.page_title)(&title)
            },
        ));
    });

    rsx! {
        if let Some(call) = answered() {
            AnsweredCard { call, on_end: move |()| answered.set(None) }
        } else {
            for call in ringing() {
                RingingCard { key: "{call.id.get()}", call, on_answer, on_decline }
            }
        }
    }
}

#[component]
fn RingingCard(
    call: IncomingCall,
    on_answer: EventHandler<IncomingCall>,
    on_decline: EventHandler<IncomingCall>,
) -> Element {
    let texts = &AdminTexts::of_reader().calls;
    let title = tablet_title(call.tablet, call.tablet_name.as_ref());
    let answered = call.clone();
    let is_audible = use_hook(|| !is_behind_the_app());
    rsx! {
        section { class: "call-card ringing", role: "alertdialog", "aria-label": texts.incoming,
            if is_audible {
                // Browsers keep it silent on a page that nobody touched yet.
                audio { src: RING, autoplay: true, r#loop: true }
            }
            h2 { "{title}" }
            p { {texts.calls_you} }
            div { class: "actions",
                button { class: "answer", onclick: move |_| on_answer.call(answered.clone()), {texts.answer} }
                button { class: "hang-up", onclick: move |_| on_decline.call(call.clone()), {texts.decline} }
            }
        }
    }
}

/// While the Android app is not in front, the phone itself rings.
fn is_behind_the_app() -> bool {
    let document = web_sys::window().and_then(|window| window.document());
    phone_app::is_present() && document.is_some_and(|document| document.hidden())
}

/// `document::Title` evaluates JavaScript text, which the content policy forbids.
fn set_page_title(title: &str) {
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        document.set_title(title);
    }
}
