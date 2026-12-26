//! Reads a chosen photo in the browser.

use dioxus::html::FileData;
use js_sys::Promise;
use wasm_bindgen_futures::JsFuture;
use web_sys::{File, FileReader, HtmlImageElement};

use crate::photo_framing::PhotoSize;

/// The file as a `data:` address, the only one of a chosen file that the content policy allows.
pub async fn address(file: &FileData) -> Option<String> {
    let file = file.inner().downcast_ref::<File>()?;
    let reader = FileReader::new().ok()?;
    let read = Promise::new(&mut |done, _| reader.set_onloadend(Some(&done)));
    reader.read_as_data_url(file).ok()?;
    JsFuture::from(read).await.ok()?;
    reader.result().ok()?.as_string()
}

/// The size of the image at this address, or `None` when the browser cannot show it.
pub async fn size(address: &str) -> Option<PhotoSize> {
    let image = HtmlImageElement::new().ok()?;
    image.set_src(address);
    JsFuture::from(image.decode()).await.ok()?;
    let size = PhotoSize {
        width: image.natural_width().into(),
        height: image.natural_height().into(),
    };
    (size.width > 0.0 && size.height > 0.0).then_some(size)
}
