use dioxus::prelude::*;
use family_tablet_model::{CallId, IncomingCall, paths};
use gloo_timers::future::TimeoutFuture;
use web_sys::UrlSearchParams;

use crate::answered_card::AnsweredCard;
use crate::feed::use_feed;
use crate::phone_app::{self, AppMessage};
use crate::texts::AdminTexts;

const MISSED_MILLISECONDS: u32 = 4_000;

#[derive(Debug, Clone, PartialEq)]
enum Answer {
    Waiting,
    Talking(IncomingCall),
    Missed,
    Over,
}

/// The call that the address asks to answer, as in `/?appel=7`. The Android app opens it.
pub fn wanted_call() -> Option<CallId> {
    let search = web_sys::window()?.location().search().ok()?;
    let id = UrlSearchParams::new_with_str(&search).ok()?.get("appel")?;
    Some(CallId::new(id.parse().ok()?))
}

/// One call and nothing else: a locked phone shows it, to whoever holds the phone.
#[component]
pub fn CallPage(wanted: CallId) -> Element {
    let texts = AdminTexts::of_reader();
    let mut answer = use_signal(|| Answer::Waiting);
    use_feed(paths::CALLS, move |calls: Option<Vec<IncomingCall>>| {
        let Some(calls) = calls.filter(|_| *answer.peek() == Answer::Waiting) else {
            return;
        };
        let call = calls.into_iter().find(|call| call.id == wanted);
        if call.is_none() {
            spawn(async move {
                TimeoutFuture::new(MISSED_MILLISECONDS).await;
                answer.set(Answer::Over);
                leave();
            });
        }
        answer.set(call.map_or(Answer::Missed, Answer::Talking));
    });
    rsx! {
        main { class: "call-page",
            match answer() {
                Answer::Waiting => rsx! { p { role: "status", {texts.common.connecting} } },
                Answer::Talking(call) => rsx! {
                    AnsweredCard {
                        call,
                        on_end: move |()| {
                            answer.set(Answer::Over);
                            leave();
                        },
                    }
                },
                Answer::Missed => rsx! { p { role: "status", {texts.calls.already_over} } },
                Answer::Over => rsx! { p { role: "status", {texts.calls.over} } },
            }
        }
    }
}

/// The app closes the page. In a browser, the back-end takes its place.
fn leave() {
    if phone_app::is_present() {
        phone_app::tell(AppMessage::CallEnded);
    } else if let Some(window) = web_sys::window() {
        // It fails only for an address that is not valid.
        let _ = window.location().replace("/");
    }
}
