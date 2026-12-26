//! The Android app, when it is what shows this page.

use js_sys::{Function, Reflect};
use wasm_bindgen::JsValue;

/// The object that both apps add to their page: see `PageActivity.kt` and `TabletPage.kt`.
const APP_OBJECT: &str = "familyTabletApp";

/// `None` in a browser.
pub fn app_object() -> Option<JsValue> {
    let app = Reflect::get(&web_sys::window()?.into(), &JsValue::from_str(APP_OBJECT)).ok()?;
    (!app.is_undefined()).then_some(app)
}

/// Sends `message` to the app. Does nothing in a browser.
pub fn tell_app(message: &str) {
    use wasm_bindgen::JsCast;

    let Some(app) = app_object() else {
        return;
    };
    let post = Reflect::get(&app, &JsValue::from_str("postMessage"));
    if let Ok(Ok(post)) = post.map(JsCast::dyn_into::<Function>) {
        // The app is closing when it no longer listens.
        let _ = post.call1(&app, &JsValue::from_str(message));
    }
}
