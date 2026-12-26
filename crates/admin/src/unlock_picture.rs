//! The pictures of the way out of the tablet's app that have words in them.

use dioxus::prelude::*;

use crate::texts::AdminTexts;

/// The app asks for the word.
#[component]
pub fn WordPicture() -> Element {
    let texts = &AdminTexts::of_reader().unlock;
    rsx! {
        TabletPicture {
            text { x: "100", y: "42", font_size: "11.5", font_weight: "700", {texts.app_title} }
            rect { x: "52", y: "52", width: "96", height: "24", rx: "5", fill: "#fff", stroke: "#0f6168", stroke_width: "1.6" }
            text { x: "100", y: "68.5", font_size: "13", {texts.app_word} }
            path { d: "M49 89h102M63 99h74", stroke: "#dfe6e7", stroke_width: "6", stroke_linecap: "round" }
        }
    }
}

/// The first button opens Android's settings.
#[component]
pub fn SettingsPicture() -> Element {
    let texts = &AdminTexts::of_reader().unlock;
    rsx! {
        TabletPicture {
            rect { x: "33", y: "34", width: "134", height: "24", rx: "6", fill: "#0f6168" }
            text { x: "100", y: "49", font_size: "7.8", font_weight: "600", fill: "#fff", {texts.app_settings} }
            rect { x: "33", y: "65", width: "134", height: "14", rx: "5", fill: "#dfe6e7" }
            rect { x: "33", y: "86", width: "134", height: "14", rx: "5", fill: "#dfe6e7" }
        }
    }
}

/// A tablet with `children` on its screen.
#[component]
fn TabletPicture(children: Element) -> Element {
    rsx! {
        svg {
            view_box: "0 0 200 130",
            "aria-hidden": "true",
            font_family: "Segoe UI, Roboto, sans-serif",
            fill: "#17262b",
            text_anchor: "middle",
            rect { width: "200", height: "130", fill: "#e2f0ef" }
            rect { x: "22", y: "14", width: "156", height: "102", rx: "10", fill: "#14181c" }
            rect { x: "29", y: "21", width: "142", height: "88", rx: "4", fill: "#fff" }
            {children}
        }
    }
}
