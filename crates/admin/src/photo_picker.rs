use dioxus::html::FileData;
use dioxus::prelude::*;

pub const ACCEPTED_FILES: &str = "image/jpeg,image/png,image/webp";

/// Something to touch to choose photos.
#[component]
pub fn PhotoPicker(
    class: &'static str,
    on_choose: EventHandler<Vec<FileData>>,
    children: Element,
) -> Element {
    rsx! {
        label { class: "photo-picker {class}",
            input {
                r#type: "file",
                accept: ACCEPTED_FILES,
                multiple: true,
                onchange: move |event: FormEvent| on_choose.call(event.files()),
            }
            {children}
        }
    }
}
