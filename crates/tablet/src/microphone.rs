use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{MediaStream, MediaStreamConstraints, MediaStreamTrack};

/// Has the browser ask for the microphone while the family sets the tablet up, so that it does not
/// ask during the first call.
pub async fn ask() {
    // A refusal shows at the first call, which then fails.
    let _ = open_once().await;
}

async fn open_once() -> Option<()> {
    let devices = web_sys::window()?.navigator().media_devices().ok()?;
    let constraints = MediaStreamConstraints::new();
    constraints.set_audio(&true.into());
    let stream = devices.get_user_media_with_constraints(&constraints).ok()?;
    let stream: MediaStream = JsFuture::from(stream).await.ok()?.unchecked_into();
    for track in stream.get_tracks() {
        track.unchecked_into::<MediaStreamTrack>().stop();
    }
    Some(())
}
