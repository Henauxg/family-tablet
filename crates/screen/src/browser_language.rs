//! The language of the browser, or of the app that shows the page.

use family_tablet_model::Language;

pub fn current() -> Language {
    let languages = web_sys::window().map(|window| window.navigator().languages());
    let tags = languages
        .into_iter()
        .flat_map(|languages| languages.to_vec());
    Language::first_known(tags.filter_map(|tag| tag.as_string()))
}

/// Tells screen readers and the browser which language the page is in.
pub fn declare(language: Language) {
    let document = web_sys::window().and_then(|window| window.document());
    if let Some(page) = document.and_then(|document| document.document_element()) {
        // This fails only if the attribute's name is invalid.
        let _ = page.set_attribute("lang", language.code());
    }
}
