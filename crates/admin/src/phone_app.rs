//! The Android app, when it is what shows this page.

use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMessage {
    /// The app can now ask the server for what makes the phone ring.
    SignedIn,
    CallEnded,
}

impl AppMessage {
    fn text(self) -> &'static str {
        match self {
            Self::SignedIn => "signed-in",
            Self::CallEnded => "call-ended",
        }
    }
}

pub fn is_present() -> bool {
    family_tablet_call::app_object().is_some()
}

/// Does nothing in a browser.
pub fn tell(message: AppMessage) {
    let Some(app) = family_tablet_call::app_object() else {
        return;
    };
    let post = Reflect::get(&app, &JsValue::from_str("postMessage"));
    if let Ok(Ok(post)) = post.map(JsCast::dyn_into::<Function>) {
        // The app is closing when it no longer listens.
        let _ = post.call1(&app, &JsValue::from_str(message.text()));
    }
}
