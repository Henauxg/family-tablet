use dioxus::prelude::*;

/// How far someone is, as a line of bars.
#[component]
pub fn Steps(current: usize, count: usize) -> Element {
    rsx! {
        div { class: "steps", role: "img", "aria-label": "Étape {current} sur {count}",
            for step in 1..=count {
                span { key: "{step}", class: if step <= current { "on" } }
            }
        }
    }
}
