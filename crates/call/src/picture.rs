use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlMediaElement, MediaStream};

/// The other side's camera.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture(pub(crate) MediaStream);

impl Picture {
    /// Plays it in a `video` element.
    pub fn show_in(&self, element: &Element) {
        if let Some(video) = element.dyn_ref::<HtmlMediaElement>() {
            video.set_src_object(Some(&self.0));
        }
    }
}
