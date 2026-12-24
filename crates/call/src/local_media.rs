use js_sys::JSON;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    MediaDevices, MediaStream, MediaStreamConstraints, MediaStreamTrack, PermissionState,
    PermissionStatus,
};

use crate::android_app;
use crate::call_error::CallError;

const MICROPHONE: &str = r#"{"audio":true}"#;
const CAMERA: &str =
    r#"{"video":{"facingMode":"user","width":{"ideal":1280},"height":{"ideal":720}}}"#;
const CAMERA_PERMISSION: &str = r#"{"name":"camera"}"#;

/// This device's microphone or camera. It turns off when it goes.
pub struct LocalMedia {
    stream: MediaStream,
}

impl LocalMedia {
    /// The browser may ask the user first.
    pub async fn microphone() -> Result<Self, CallError> {
        Self::open(MICROPHONE).await
    }

    /// The browser may ask the user first.
    pub async fn camera() -> Result<Self, CallError> {
        Self::open(CAMERA).await
    }

    /// The camera, or `None` when it is not allowed, or when the browser would have to ask.
    pub async fn allowed_camera() -> Option<Self> {
        // The apps answer by themselves, while a web view never says that the camera is allowed.
        let never_asks = android_app::app_object().is_some();
        if !never_asks && camera_permission().await != Some(PermissionState::Granted) {
            return None;
        }
        Self::camera().await.ok()
    }

    pub(crate) fn stream(&self) -> &MediaStream {
        &self.stream
    }

    pub(crate) fn tracks(&self) -> impl Iterator<Item = MediaStreamTrack> {
        self.stream
            .get_tracks()
            .into_iter()
            .map(JsCast::unchecked_into)
    }

    async fn open(constraints: &str) -> Result<Self, CallError> {
        let constraints: MediaStreamConstraints = JSON::parse(constraints)?.unchecked_into();
        let stream = devices()?.get_user_media_with_constraints(&constraints)?;
        Ok(Self {
            stream: JsFuture::from(stream).await?.unchecked_into(),
        })
    }
}

impl Drop for LocalMedia {
    fn drop(&mut self) {
        for track in self.tracks() {
            track.stop();
        }
    }
}

/// What the browser would answer, or `None` when it does not say.
async fn camera_permission() -> Option<PermissionState> {
    let permissions = web_sys::window()?.navigator().permissions().ok()?;
    let camera = JSON::parse(CAMERA_PERMISSION).ok()?;
    let query = permissions.query(camera.unchecked_ref()).ok()?;
    let status: PermissionStatus = JsFuture::from(query).await.ok()?.unchecked_into();
    Some(status.state())
}

/// Browsers have none on a page without HTTPS, unless the server is on the same computer.
fn devices() -> Result<MediaDevices, JsValue> {
    let window = web_sys::window().ok_or(JsValue::UNDEFINED)?;
    let devices = window.navigator().media_devices()?;
    if devices.is_undefined() {
        return Err(JsValue::from_str("no media devices"));
    }
    Ok(devices)
}
