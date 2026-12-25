//! The Android app, when it is what shows this page.

use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

/// What the app adds to the browser's name: see `PageActivity.kt`.
const APP_PRODUCT: &str = "FamilyTablet/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMessage {
    /// The app can now ask the server for what makes the phone ring.
    SignedIn,
    CallEnded,
    /// The app shows again what makes the phone ring, and tries it.
    CheckRinging,
}

impl AppMessage {
    fn text(self) -> &'static str {
        match self {
            Self::SignedIn => "signed-in",
            Self::CallEnded => "call-ended",
            Self::CheckRinging => "check-ringing",
        }
    }
}

pub fn is_present() -> bool {
    family_tablet_call::app_object().is_some()
}

/// The app's version, or `None` in a browser and in the apps before 0.2.2, which do not give it.
pub fn version() -> Option<String> {
    let agent = web_sys::window()?.navigator().user_agent().ok()?;
    version_in(&agent).map(str::to_owned)
}

fn version_in(agent: &str) -> Option<&str> {
    let mut products = agent.split_whitespace();
    products.find_map(|product| product.strip_prefix(APP_PRODUCT))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_gives_its_version() {
        let browser = "Mozilla/5.0 (Linux; Android 14; wv) Chrome/140.0.0.0 Mobile Safari/537.36";
        assert_eq!(version_in(browser), None);
        let app = format!("{browser} FamilyTablet/0.2.2");
        assert_eq!(version_in(&app), Some("0.2.2"));
    }
}
