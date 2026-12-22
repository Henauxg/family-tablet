use dioxus::core::Task;
use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use family_tablet_call::{CallEvent, Ending, LocalMedia, Picture};
use family_tablet_model::{IncomingCall, paths};
use gloo_timers::future::TimeoutFuture;

use crate::api;
use crate::app::{Session, note_error};
use crate::feed::use_feed;
use crate::tablet_title::tablet_title;

const RING: Asset = asset!("/assets/ring.wav");
/// How long the page says why a call ended.
const ENDING_MILLISECONDS: u32 = 8_000;
const PAGE_TITLE: &str = "Tablette de la famille";

/// The call that this page answered.
#[derive(Debug, Clone, PartialEq)]
struct AnsweredCall {
    title: String,
    phase: Phase,
    picture: Option<Picture>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Connecting,
    Talking,
    Over(&'static str),
}

/// Rings when a tablet calls the member, whichever page is shown, and holds the call.
#[component]
pub fn CallDesk() -> Element {
    let session: Signal<Session> = use_context();
    let mut ringing: Signal<Vec<IncomingCall>> = use_signal(Vec::new);
    let mut answered: Signal<Option<AnsweredCall>> = use_signal(|| None);
    let mut task: Signal<Option<Task>> = use_signal(|| None);
    use_feed(paths::CALLS, move |calls: Option<Vec<IncomingCall>>| {
        // The server sends the same list every 5 seconds: the ringing must not start again.
        let calls = calls.unwrap_or_default();
        if *ringing.peek() != calls {
            ringing.set(calls);
        }
    });

    let on_answer = move |call: IncomingCall| {
        answered.set(Some(AnsweredCall {
            title: tablet_title(call.tablet, call.tablet_name.as_ref()),
            phase: Phase::Connecting,
            picture: None,
        }));
        let talk = spawn(async move {
            if let Some(explanation) = talk(call, answered).await {
                if let Some(call) = answered.write().as_mut() {
                    call.phase = Phase::Over(explanation);
                    call.picture = None;
                }
                TimeoutFuture::new(ENDING_MILLISECONDS).await;
            }
            answered.set(None);
        });
        task.set(Some(talk));
    };
    let on_decline = move |call: IncomingCall| async move {
        // When it fails, the call still rings, or has just stopped.
        if let Err(error) = api::decline_call(call.id).await {
            note_error(session, error);
        }
    };
    let on_end = move |_| {
        if let Some(task) = task.take() {
            task.cancel();
        }
        answered.set(None);
    };

    use_effect(move || {
        let calls = ringing.read();
        let caller = calls.first().filter(|_| answered.read().is_none());
        set_page_title(&caller.map_or_else(
            || PAGE_TITLE.to_owned(),
            |call| {
                let title = tablet_title(call.tablet, call.tablet_name.as_ref());
                format!("☎ {title} appelle")
            },
        ));
    });

    rsx! {
        if let Some(AnsweredCall { title, phase, picture }) = answered() {
            section { class: "call-card", "aria-label": "Appel",
                if let Some(picture) = picture {
                    video {
                        autoplay: true,
                        muted: true,
                        playsinline: true,
                        "aria-label": "Caméra de la tablette",
                        onmounted: move |event| picture.show_in(&event.as_web_event()),
                    }
                }
                h2 { "{title}" }
                p { role: "status",
                    match phase {
                        Phase::Connecting => "Connexion…",
                        Phase::Talking => "Appel en cours",
                        Phase::Over(explanation) => explanation,
                    }
                }
                div { class: "actions",
                    if let Phase::Over(_) = phase {
                        button { onclick: on_end, "Fermer" }
                    } else {
                        button { class: "hang-up", onclick: on_end, "Raccrocher" }
                    }
                }
            }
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
    let title = tablet_title(call.tablet, call.tablet_name.as_ref());
    let answered = call.clone();
    rsx! {
        section { class: "call-card ringing", role: "alertdialog", "aria-label": "Appel entrant",
            // Browsers keep it silent on a page that nobody touched yet.
            audio { src: RING, autoplay: true, r#loop: true }
            h2 { "{title}" }
            p { "vous appelle" }
            div { class: "actions",
                button { class: "answer", onclick: move |_| on_answer.call(answered.clone()), "Répondre" }
                button { class: "hang-up", onclick: move |_| on_decline.call(call.clone()), "Refuser" }
            }
        }
    }
}

/// `document::Title` evaluates JavaScript text, which the content policy forbids.
fn set_page_title(title: &str) {
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        document.set_title(title);
    }
}

/// Holds the call until the tablet ends it. It returns what the member must know, if anything.
async fn talk(
    call: IncomingCall,
    mut answered: Signal<Option<AnsweredCall>>,
) -> Option<&'static str> {
    const FAILED: &str = "La connexion avec la tablette n’a pas pu s’établir.";
    // The tablet rings on while the browser asks for the microphone.
    let Ok(microphone) = LocalMedia::microphone().await else {
        return Some("Le navigateur n’a pas accès au micro. Autorisez-le, puis rappelez.");
    };
    let ending = family_tablet_call::answer(call.id, microphone, |event| {
        if let Some(call) = answered.write().as_mut() {
            match event {
                CallEvent::Connected(_) => call.phase = Phase::Talking,
                CallEvent::Picture(picture) => call.picture = Some(picture),
            }
        }
    });
    match ending.await {
        Ok(Ending::HungUp) => None,
        Ok(Ending::Unanswered) => Some("L’appel est déjà terminé."),
        Ok(Ending::Failed | Ending::UsePhone) | Err(_) => Some(FAILED),
    }
}
