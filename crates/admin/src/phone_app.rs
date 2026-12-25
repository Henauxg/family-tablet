//! The Android app, when it is what shows this page.

use family_tablet_model::AppVersion;
use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMessage {
    /// The app can now ask the server for what makes the phone ring.
    SignedIn,
    CallEnded,
    /// The app shows again what makes the phone ring, and tries it.
    CheckRinging,
    /// The app looks for a new version now, instead of once a day.
    SearchUpdate,
    /// The server refuses this version of the app.
    UpdateNeeded,
}

impl AppMessage {
    fn text(self) -> &'static str {
        match self {
            Self::SignedIn => "signed-in",
            Self::CallEnded => "call-ended",
            Self::CheckRinging => "check-ringing",
            Self::SearchUpdate => "search-update",
            Self::UpdateNeeded => "update-needed",
        }
    }
}

pub fn is_present() -> bool {
    family_tablet_call::app_object().is_some()
}

/// The app's version, or `None` in a browser and in the apps before 0.2.2, which do not give it.
pub fn version() -> Option<AppVersion> {
    let agent = web_sys::window()?.navigator().user_agent().ok()?;
    AppVersion::from_user_agent(&agent)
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
