use dioxus::prelude::*;

use crate::texts::AdminTexts;

/// How far someone is, as a line of bars.
#[component]
pub fn Steps(current: usize, count: usize) -> Element {
    let texts = &AdminTexts::of_reader().common;
    rsx! {
        div { class: "steps", role: "img", "aria-label": (texts.step)(current, count),
            for step in 1..=count {
                span { key: "{step}", class: if step <= current { "on" } }
            }
        }
    }
}
