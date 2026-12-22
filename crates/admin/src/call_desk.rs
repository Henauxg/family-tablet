use dioxus::core::Task;
use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use family_tablet_call::{CallEvent, Ending, LocalMedia, Picture};
use family_tablet_model::{CallCamera, IncomingCall, paths};
use futures_channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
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
#[derive(Clone)]
struct AnsweredCall {
    title: String,
    phase: Phase,
    picture: Option<Picture>,
    camera: CameraState,
    last_request: CallCamera,
    camera_requests: UnboundedSender<CallCamera>,
}

/// The tablet's camera, as the call's button shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CameraState {
    Off,
    /// The tablet has not answered yet.
    Asked,
    On,
    Refused,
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
        let (camera_requests, requests) = mpsc::unbounded();
        answered.set(Some(AnsweredCall {
            title: tablet_title(call.tablet, call.tablet_name.as_ref()),
            phase: Phase::Connecting,
            picture: None,
            camera: CameraState::Off,
            last_request: CallCamera::Off,
            camera_requests,
        }));
        let talk = spawn(async move {
            if let Some(explanation) = talk(call, requests, answered).await {
                if let Some(call) = answered.write().as_mut() {
                    call.phase = Phase::Over(explanation);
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
    let mut ask_camera = move |wanted: CallCamera| {
        if let Some(call) = answered.write().as_mut() {
            call.camera = CameraState::Asked;
            call.last_request = wanted;
            // It fails only once the call is over.
            let _ = call.camera_requests.unbounded_send(wanted);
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
        if let Some(AnsweredCall { title, phase, picture, camera, .. }) = answered() {
            section { class: "call-card", "aria-label": "Appel",
                if let (Some(picture), Phase::Talking, CameraState::On) = (picture, phase, camera) {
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
                if camera == CameraState::Refused && phase == Phase::Talking {
                    p { role: "status", "Le navigateur de la tablette n’autorise pas sa caméra." }
                }
                div { class: "actions",
                    if phase == Phase::Talking {
                        if camera == CameraState::On {
                            button { onclick: move |_| ask_camera(CallCamera::Off), "Couper la caméra" }
                        } else {
                            button {
                                disabled: camera == CameraState::Asked,
                                onclick: move |_| ask_camera(CallCamera::On),
                                "Voir la personne"
                            }
                        }
                    }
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
    camera_requests: UnboundedReceiver<CallCamera>,
    mut answered: Signal<Option<AnsweredCall>>,
) -> Option<&'static str> {
    const FAILED: &str = "La connexion avec la tablette n’a pas pu s’établir.";
    // The tablet rings on while the browser asks for the microphone.
    let Ok(microphone) = LocalMedia::microphone().await else {
        return Some("Le navigateur n’a pas accès au micro. Autorisez-le, puis rappelez.");
    };
    let ending = family_tablet_call::answer(call.id, microphone, camera_requests, |event| {
        if let Some(call) = answered.write().as_mut() {
            match event {
                CallEvent::Connected => call.phase = Phase::Talking,
                CallEvent::Camera(camera) => {
                    call.camera = match (camera, call.last_request) {
                        (CallCamera::On, _) => CameraState::On,
                        (CallCamera::Off, CallCamera::On) => CameraState::Refused,
                        (CallCamera::Off, CallCamera::Off) => CameraState::Off,
                    }
                }
                CallEvent::Picture(picture) => call.picture = Some(picture),
            }
        }
    });
    match ending.await {
        Ok(Ending::HungUp) => None,
        Ok(Ending::Unanswered) => Some("L’appel est déjà terminé."),
        Ok(Ending::Failed) | Err(_) => Some(FAILED),
    }
}
