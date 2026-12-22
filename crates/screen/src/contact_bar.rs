use dioxus::prelude::*;

use crate::contact::{Contact, Face};

const HANDSET: &str = "M6.62 10.79c1.44 2.83 3.76 5.14 6.59 6.59l2.2-2.2c.27-.27.67-.36 1.02-.24 1.12.37 2.33.57 3.57.57.55 0 1 .45 1 1V20c0 .55-.45 1-1 1-9.39 0-17-7.61-17-17 0-.55.45-1 1-1h3.5c.55 0 1 .45 1 1 0 1.25.2 2.45.57 3.57.11.35.03.74-.25 1.02l-2.2 2.2z";

const LONG_WORD: usize = 7;

#[component]
pub fn ContactBar(contacts: Vec<Contact>, on_call: EventHandler<Contact>) -> Element {
    rsx! {
        div { class: "contacts",
            for contact in contacts {
                button {
                    key: "{contact.card.id.get()}",
                    class: "contact",
                    class: if has_long_word(contact.name()) { "long-name" },
                    onclick: {
                        let contact = contact.clone();
                        move |_| on_call.call(contact.clone())
                    },
                    Face { contact: contact.clone() }
                    span {
                        small { "Appeler" }
                        "{contact.name()}"
                    }
                    svg { class: "phone", view_box: "-6 -6 36 36",
                        circle { cx: "12", cy: "12", r: "18" }
                        path { d: HANDSET }
                    }
                }
            }
        }
    }
}

/// Whether the name needs smaller letters beside other contacts.
fn has_long_word(name: &str) -> bool {
    name.split([' ', '-'])
        .any(|word| word.chars().count() > LONG_WORD)
}
