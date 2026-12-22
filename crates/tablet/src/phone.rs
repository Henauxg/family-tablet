//! Calls to real phones, with Twilio's JavaScript SDK, which `assets/twilio` holds.

use family_tablet_call::Ending;
use family_tablet_model::{CallToken, ContactId, paths};
use futures_channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use futures_util::StreamExt;
use futures_util::future::{self, Either};
use gloo_net::http::Request;
use gloo_timers::future::TimeoutFuture;
use js_sys::{JSON, Promise};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// `maxCallSignalingTimeoutMs` lets a call survive a short cut of the Wi-Fi.
const DEVICE_OPTIONS: &str =
    r#"{"codecPreferences":["opus","pcmu"],"maxCallSignalingTimeoutMs":30000,"logLevel":"warn"}"#;
/// The server stops the ringing before. Later, something is wrong.
const MAX_WAIT_MILLISECONDS: u32 = 60_000;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Twilio)]
    type Device;

    #[wasm_bindgen(catch, constructor, js_namespace = Twilio)]
    fn new(token: &str, options: &JsValue) -> Result<Device, JsValue>;

    #[wasm_bindgen(catch, method)]
    fn connect(this: &Device, options: &JsValue) -> Result<Promise, JsValue>;

    #[wasm_bindgen(method)]
    fn destroy(this: &Device);

    /// A `Device` or a `Call`.
    type EventSource;

    #[wasm_bindgen(method)]
    fn on(this: &EventSource, event: &str, listener: &JsValue);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineEvent {
    Answered,
    Ended,
    Broken,
}

/// Ends the call and frees the microphone when it goes.
struct OpenDevice {
    device: Device,
    _listeners: Vec<Closure<dyn FnMut()>>,
}

impl Drop for OpenDevice {
    fn drop(&mut self) {
        self.device.destroy();
    }
}

pub async fn call(contact: ContactId, on_answer: impl FnOnce()) -> Ending {
    let Some((_device, mut events)) = dial(contact).await else {
        return Ending::Failed;
    };
    let wait = TimeoutFuture::new(MAX_WAIT_MILLISECONDS);
    match future::select(events.next(), wait).await {
        Either::Left((Some(LineEvent::Answered), _)) => on_answer(),
        Either::Left((Some(LineEvent::Ended), _)) => return Ending::Unanswered,
        Either::Left((Some(LineEvent::Broken) | None, _)) | Either::Right(_) => {
            return Ending::Failed;
        }
    }
    // During the call, the SDK repairs what it can, and ends the call when it cannot.
    while let Some(event) = events.next().await {
        if event == LineEvent::Ended {
            break;
        }
    }
    Ending::HungUp
}

async fn dial(contact: ContactId) -> Option<(OpenDevice, UnboundedReceiver<LineEvent>)> {
    let answer = Request::post(paths::CALL_TOKEN).send().await.ok()?;
    let CallToken { token } = answer.json().await.ok()?;
    let options = JSON::parse(DEVICE_OPTIONS).ok()?;
    let (sender, events) = mpsc::unbounded();
    let mut open = OpenDevice {
        device: Device::new(&token, &options).ok()?,
        _listeners: Vec::new(),
    };
    let device: &EventSource = open.device.unchecked_ref();
    open._listeners
        .push(listen(device, "error", LineEvent::Broken, &sender));

    let parameters = format!(
        r#"{{"params":{{"{}":"{}"}}}}"#,
        paths::CALLED_CONTACT,
        contact.get()
    );
    let connection = open.device.connect(&JSON::parse(&parameters).ok()?).ok()?;
    let call: EventSource = JsFuture::from(connection).await.ok()?.unchecked_into();
    for (name, event) in [
        ("accept", LineEvent::Answered),
        ("disconnect", LineEvent::Ended),
        ("cancel", LineEvent::Ended),
        ("reject", LineEvent::Ended),
        ("error", LineEvent::Broken),
    ] {
        open._listeners.push(listen(&call, name, event, &sender));
    }
    Some((open, events))
}

fn listen(
    source: &EventSource,
    name: &str,
    event: LineEvent,
    sender: &UnboundedSender<LineEvent>,
) -> Closure<dyn FnMut()> {
    let sender = sender.clone();
    let listener = Closure::<dyn FnMut()>::new(move || {
        // It fails only once the call is over.
        let _ = sender.unbounded_send(event);
    });
    source.on(name, listener.as_ref());
    listener
}
