//! The tablet's Android app, when it is what shows this page.

use family_tablet_model::TabletLanguage;

/// The app's own screens then follow the family's choice. Does nothing in a browser.
pub fn tell_language(language: TabletLanguage) {
    family_tablet_call::tell_app(&message(language));
}

/// `ScreenLanguage.kt` reads it.
fn message(language: TabletLanguage) -> String {
    format!("language:{}", language.code())
}

#[cfg(test)]
mod tests {
    use family_tablet_model::Language;

    use super::*;

    #[test]
    fn the_message_is_the_one_that_the_app_reads() {
        assert_eq!(message(TabletLanguage::Automatic), "language:automatic");
        let italian = TabletLanguage::Fixed(Language::Italian);
        assert_eq!(message(italian), "language:it");
    }
}
