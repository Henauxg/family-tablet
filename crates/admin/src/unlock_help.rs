use dioxus::prelude::*;

use crate::texts::AdminTexts;
use crate::unlock_picture::{SettingsPicture, WordPicture};

const CORNER: Asset = asset!("/assets/unlock_corner.svg");
const LOCKED: Asset = asset!("/assets/unlock_locked.svg");

/// Shows the family how to leave the tablet's app, which locks the tablet. The app has these words
/// and this corner.
#[component]
pub fn UnlockHelp() -> Element {
    let texts = &AdminTexts::of_reader().unlock;
    rsx! {
        details { class: "setting fold unlock-help",
            summary {
                div {
                    h2 { {texts.title} }
                    p { class: "hint", {texts.hint} }
                }
            }
            ol {
                Step { title: texts.corner, text: texts.corner_text, img { src: CORNER, alt: "" } }
                Step { title: texts.word, text: texts.word_text, WordPicture {} }
                Step { title: texts.settings, text: texts.settings_text, SettingsPicture {} }
                Step { title: texts.home, text: texts.home_text, img { src: LOCKED, alt: "" } }
            }
            p { class: "note",
                b { {texts.no_answer} }
                " {texts.no_answer_text}"
            }
        }
    }
}

/// `children` is a picture. The text says what it shows, so screen readers skip it.
#[component]
fn Step(title: &'static str, text: &'static str, children: Element) -> Element {
    rsx! {
        li {
            {children}
            div {
                b { "{title}" }
                p { "{text}" }
            }
        }
    }
}
