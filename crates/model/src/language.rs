use serde::{Deserialize, Serialize};

/// A language in which the pages can be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    English,
    French,
    German,
    Spanish,
    Italian,
}

impl Language {
    pub const ALL: [Self; 5] = [
        Self::English,
        Self::French,
        Self::German,
        Self::Spanish,
        Self::Italian,
    ];

    /// The language of saved data that names none.
    pub fn when_missing() -> Self {
        Self::French
    }

    /// The first of `wanted` that is among them, or else English. Each is a tag such as `fr-CA`.
    pub fn first_known(wanted: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        wanted
            .into_iter()
            .find_map(|tag| Self::from_tag(tag.as_ref()))
            .unwrap_or(Self::English)
    }

    /// The code of the language, as in a page's `lang` attribute.
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
            Self::German => "de",
            Self::Spanish => "es",
            Self::Italian => "it",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language| language.code() == code)
    }

    /// The name of the language, in this language.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::French => "Français",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::Italian => "Italiano",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        let code = tag.split(['-', '_']).next()?;
        Self::from_code(&code.to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_known_language_is_chosen() {
        assert_eq!(Language::first_known(["fr-CA", "en"]), Language::French);
        assert_eq!(
            Language::first_known(["pt-BR", "ES", "it"]),
            Language::Spanish
        );
        assert_eq!(Language::first_known(["pt", "fra"]), Language::English);
        assert_eq!(Language::first_known([""; 0]), Language::English);
    }

    #[test]
    fn the_codes_and_the_saved_names_are_pinned() {
        assert_eq!(
            serde_json::to_string(&Language::ALL).unwrap(),
            r#"["English","French","German","Spanish","Italian"]"#
        );
        assert_eq!(
            Language::ALL.map(Language::code),
            ["en", "fr", "de", "es", "it"]
        );
        for language in Language::ALL {
            assert_eq!(Language::from_code(language.code()), Some(language));
        }
    }
}
