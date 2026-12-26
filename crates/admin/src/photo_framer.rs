use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use family_tablet_model::FaceFrame;
use web_sys::Element as WebElement;

use crate::photo_file;
use crate::photo_framing::PhotoFraming;
use crate::texts::AdminTexts;

/// The square is 100 wide in the picture, which shows a little of the photo around it.
const SIDE: f64 = 100.0;
const VIEW_BOX: &str = "-4 -4 108 108";
const VIEW_SIDE: f64 = 108.0;
/// The whole picture, without the circle that the face has.
const AROUND_THE_FACE: &str = "M-4 -4H104V104H-4ZM0 50a50 50 0 1 0 100 0a50 50 0 1 0-100 0Z";
/// How far an arrow key moves the photo, in sides of the square.
const KEY_STEP: f64 = 0.04;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hold {
    pointer: i32,
    x: f64,
    y: f64,
}

/// Moves and enlarges a photo behind the circle of a contact's face.
#[component]
pub fn PhotoFramer(
    /// Tells the fields of several framers apart.
    id: String,
    image: String,
    start: FaceFrame,
    is_saving: bool,
    on_save: EventHandler<FaceFrame>,
    on_cancel: EventHandler<()>,
    /// The browser cannot show the photo.
    on_unreadable: EventHandler<()>,
) -> Element {
    let texts = AdminTexts::of_reader();
    let mut framing: Signal<Option<PhotoFraming>> = use_signal(|| None);
    let mut picture: Signal<Option<WebElement>> = use_signal(|| None);
    let mut hold: Signal<Option<Hold>> = use_signal(|| None);

    let address = image.clone();
    use_future(move || {
        let address = address.clone();
        async move {
            match photo_file::size(&address).await {
                Some(size) => framing.set(Some(PhotoFraming::new(size, start))),
                None => on_unreadable.call(()),
            }
        }
    });

    let mut move_by = move |right: f64, down: f64| {
        framing.with_mut(|framing| {
            if let Some(framing) = framing {
                *framing = framing.moved(right, down);
            }
        });
    };
    let take = move |event: PointerEvent| {
        // A second finger does not move the photo.
        if hold.peek().is_some() {
            return;
        }
        let (pointer, place) = (event.pointer_id(), event.client_coordinates());
        if let Some(picture) = &*picture.peek() {
            // Without the capture, the photo stops when the mouse leaves the picture.
            let _ = picture.set_pointer_capture(pointer);
        }
        hold.set(Some(Hold {
            pointer,
            x: place.x,
            y: place.y,
        }));
    };
    let drag = move |event: PointerEvent| {
        let Some(held) = *hold.peek() else {
            return;
        };
        let width = picture
            .peek()
            .as_ref()
            .map_or(0.0, |picture| picture.get_bounding_client_rect().width());
        if event.pointer_id() != held.pointer || width <= 0.0 {
            return;
        }
        let place = event.client_coordinates();
        let side = width * SIDE / VIEW_SIDE;
        move_by((place.x - held.x) / side, (place.y - held.y) / side);
        hold.set(Some(Hold {
            x: place.x,
            y: place.y,
            ..held
        }));
    };
    let release = move |event: PointerEvent| {
        if hold
            .peek()
            .is_some_and(|held| held.pointer == event.pointer_id())
        {
            hold.set(None);
        }
    };
    let press = move |event: KeyboardEvent| {
        let (right, down) = match event.key() {
            Key::ArrowLeft => (-KEY_STEP, 0.0),
            Key::ArrowRight => (KEY_STEP, 0.0),
            Key::ArrowUp => (0.0, -KEY_STEP),
            Key::ArrowDown => (0.0, KEY_STEP),
            _ => return,
        };
        event.prevent_default();
        move_by(right, down);
    };
    let enlarge = move |event: FormEvent| {
        let Ok(zoom) = event.value().parse() else {
            return;
        };
        framing.with_mut(|framing| {
            if let Some(framing) = framing {
                *framing = framing.zoomed(zoom);
            }
        });
    };

    let Some(shown) = framing() else {
        return rsx! { p { role: "status", {texts.common.loading} } };
    };
    let size = shown.size();
    rsx! {
        div { class: "photo-framer",
            h2 { {texts.contacts.adjust_photo} }
            p { class: "hint", id: "{id}-help", {texts.contacts.adjust_help} }
            div {
                class: "framed",
                tabindex: 0,
                role: "group",
                "aria-label": texts.contacts.adjust_photo,
                "aria-describedby": "{id}-help",
                onmounted: move |event| picture.set(Some(event.as_web_event())),
                onpointerdown: take,
                onpointermove: drag,
                onpointerup: release,
                onpointercancel: release,
                onkeydown: press,
                svg { view_box: VIEW_BOX,
                    image {
                        href: "{image}",
                        x: shown.left() * SIDE,
                        y: shown.top() * SIDE,
                        width: size.width * SIDE,
                        height: size.height * SIDE,
                    }
                    path { class: "around", d: AROUND_THE_FACE, fill_rule: "evenodd" }
                    circle { cx: 50, cy: 50, r: 50 }
                }
            }
            label { r#for: "{id}-zoom", {texts.contacts.photo_size} }
            input {
                id: "{id}-zoom",
                r#type: "range",
                min: PhotoFraming::MIN_ZOOM,
                max: PhotoFraming::MAX_ZOOM,
                step: 0.01,
                value: shown.zoom(),
                oninput: enlarge,
            }
            div { class: "actions",
                button {
                    class: "primary",
                    disabled: is_saving,
                    onclick: move |_| on_save.call(shown.frame()),
                    {texts.common.save}
                }
                button { disabled: is_saving, onclick: move |_| on_cancel.call(()), {texts.common.cancel} }
            }
        }
    }
}
