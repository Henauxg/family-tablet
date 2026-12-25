use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use family_tablet_call::{CallEvent, Ending, LocalMedia, Picture};
use family_tablet_model::{CallCamera, IncomingCall};
use futures_channel::mpsc::{self, UnboundedReceiver};
use gloo_timers::future::TimeoutFuture;

use crate::phone_app::{self, AppMessage};
use crate::tablet_title::tablet_title;

/// How long the page says why a call ended.
const ENDING_MILLISECONDS: u32 = 8_000;

#[derive(Clone)]
struct CallState {
    phase: Phase,
    picture: Option<Picture>,
    camera: CameraState,
    last_request: CallCamera,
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

/// Answers `call`, and holds it until one side ends it. It hangs up when it is no longer shown.
#[component]
pub fn AnsweredCard(call: IncomingCall, on_end: EventHandler<()>) -> Element {
    let title = tablet_title(call.tablet, call.tablet_name.as_ref());
    let mut state = use_signal(|| CallState {
        phase: Phase::Connecting,
        picture: None,
        camera: CameraState::Off,
        last_request: CallCamera::Off,
    });
    let camera_requests = use_hook(|| {
        let (camera_requests, requests) = mpsc::unbounded();
        spawn(async move {
            if let Some(explanation) = talk(call, requests, state).await {
                state.write().phase = Phase::Over(explanation);
                TimeoutFuture::new(ENDING_MILLISECONDS).await;
            }
            on_end.call(());
        });
        camera_requests
    });
    use_drop(|| phone_app::tell(AppMessage::CallEnded));

    let ask_camera = use_callback(move |wanted: CallCamera| {
        let mut state = state.write();
        state.camera = CameraState::Asked;
        state.last_request = wanted;
        // It fails only once the call is over.
        let _ = camera_requests.unbounded_send(wanted);
    });
    let CallState {
        phase,
        picture,
        camera,
        ..
    } = state();
    rsx! {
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
                    button { onclick: move |_| on_end.call(()), "Fermer" }
                } else {
                    button { class: "hang-up", onclick: move |_| on_end.call(()), "Raccrocher" }
                }
            }
        }
    }
}

/// Holds the call until the tablet ends it. It returns what the member must know, if anything.
async fn talk(
    call: IncomingCall,
    camera_requests: UnboundedReceiver<CallCamera>,
    mut state: Signal<CallState>,
) -> Option<&'static str> {
    const FAILED: &str = "La connexion avec la tablette n’a pas pu s’établir.";
    // The tablet rings on while the browser asks for the microphone.
    let Ok(microphone) = LocalMedia::microphone().await else {
        return Some(if phone_app::is_present() {
            "L’application n’a pas accès au micro. Autorisez-le dans les réglages du téléphone."
        } else {
            "Le navigateur n’a pas accès au micro. Autorisez-le, puis rappelez."
        });
    };
    let ending = family_tablet_call::answer(call.id, microphone, camera_requests, |event| {
        let mut state = state.write();
        match event {
            // This side did it.
            CallEvent::Answered => {}
            CallEvent::Connected => state.phase = Phase::Talking,
            CallEvent::Camera(camera) => {
                state.camera = match (camera, state.last_request) {
                    (CallCamera::On, _) => CameraState::On,
                    (CallCamera::Off, CallCamera::On) => CameraState::Refused,
                    (CallCamera::Off, CallCamera::Off) => CameraState::Off,
                }
            }
            CallEvent::Picture(picture) => state.picture = Some(picture),
        }
    });
    match ending.await {
        Ok(Ending::HungUp) => None,
        Ok(Ending::Unanswered) => Some("L’appel est déjà terminé."),
        Ok(Ending::Failed) | Err(_) => Some(FAILED),
    }
}
