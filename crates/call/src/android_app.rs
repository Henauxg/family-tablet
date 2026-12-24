//! The Android app, when it is what shows this page.

use js_sys::Reflect;
use wasm_bindgen::JsValue;

/// The object that both apps add to their page: see `PageActivity.kt` and `TabletPage.kt`.
const APP_OBJECT: &str = "familyTabletApp";

/// `None` in a browser.
pub fn app_object() -> Option<JsValue> {
    let app = Reflect::get(&web_sys::window()?.into(), &JsValue::from_str(APP_OBJECT)).ok()?;
    (!app.is_undefined()).then_some(app)
}
