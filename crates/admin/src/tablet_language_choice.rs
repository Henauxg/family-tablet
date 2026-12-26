use dioxus::prelude::*;
use family_tablet_model::{Language, TabletLanguage};

use crate::texts::AdminTexts;

/// Chooses the language of the tablet's screen. `children` go under it.
#[component]
pub fn TabletLanguageChoice(
    chosen: TabletLanguage,
    on_change: EventHandler<TabletLanguage>,
    children: Element,
) -> Element {
    let texts = &AdminTexts::of_reader().settings;
    rsx! {
        section { class: "setting",
            div {
                label { r#for: "tablet-language", {texts.tablet_language} }
                p { class: "hint", id: "tablet-language-hint", {texts.tablet_language_hint} }
            }
            select {
                id: "tablet-language",
                "aria-describedby": "tablet-language-hint",
                onchange: move |event: FormEvent| {
                    if let Some(language) = TabletLanguage::from_code(&event.value()) {
                        on_change.call(language);
                    }
                },
                option {
                    value: TabletLanguage::Automatic.code(),
                    selected: chosen == TabletLanguage::Automatic,
                    {texts.automatic}
                }
                for language in Language::ALL {
                    option {
                        key: "{language.code()}",
                        value: TabletLanguage::Fixed(language).code(),
                        lang: language.code(),
                        selected: chosen == TabletLanguage::Fixed(language),
                        {language.name()}
                    }
                }
            }
            {children}
        }
    }
}
