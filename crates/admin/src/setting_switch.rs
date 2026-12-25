use dioxus::prelude::*;

/// A setting that is on or off, with what it changes. `children` go under it.
#[component]
pub fn SettingSwitch(
    id: &'static str,
    label: &'static str,
    hint: &'static str,
    is_on: bool,
    on_change: EventHandler<bool>,
    children: Element,
) -> Element {
    rsx! {
        section { class: "setting",
            div {
                label { r#for: id, "{label}" }
                p { class: "hint", id: "{id}-hint", "{hint}" }
            }
            input {
                id,
                class: "switch",
                r#type: "checkbox",
                role: "switch",
                "aria-describedby": "{id}-hint",
                checked: is_on,
                onchange: move |event: FormEvent| on_change.call(event.checked()),
            }
            {children}
        }
    }
}
