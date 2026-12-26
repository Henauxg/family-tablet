use dioxus::prelude::*;

use crate::app::APP_NAME;
use crate::icon::{Icon, Shape};
use crate::page::Page;
use crate::texts::AdminTexts;

/// The way to each page: on the left, or at the bottom of a phone.
#[component]
pub fn Sidebar(
    current: Page,
    member_name: String,
    on_open: EventHandler<Page>,
    on_sign_out: EventHandler<()>,
) -> Element {
    let texts = AdminTexts::of_reader();
    let initial: String = member_name
        .chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .collect();
    rsx! {
        header { class: "sidebar",
            p { class: "brand",
                Icon { shape: Shape::Tablet }
                {APP_NAME}
            }
            nav { "aria-label": texts.pages.menu,
                for page in Page::ALL {
                    button {
                        key: "{page:?}",
                        "aria-current": if page == current { "page" },
                        onclick: move |_| on_open.call(page),
                        Icon { shape: page.icon() }
                        {page.title(&texts.pages)}
                    }
                }
            }
            div { class: "account",
                span { class: "initial", "aria-hidden": "true", "{initial}" }
                span { "{member_name}" }
                button {
                    class: "icon-button",
                    "aria-label": texts.common.sign_out,
                    title: texts.common.sign_out,
                    onclick: move |_| on_sign_out.call(()),
                    Icon { shape: Shape::SignOut }
                }
            }
        }
    }
}
