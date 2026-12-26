use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::language::Language;

/// How the family wants the tablet to behave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabletSettings {
    pub photo_interval: PhotoInterval,
    pub night_calls: NightCalls,
    /// Missing in the state that a tablet kept before this setting.
    #[serde(default)]
    pub tablet_hang_up: TabletHangUp,
    /// Missing in the state that a tablet kept before this setting.
    #[serde(default = "TabletLanguage::when_missing")]
    pub language: TabletLanguage,
}

impl Default for TabletSettings {
    fn default() -> Self {
        Self {
            photo_interval: PhotoInterval::DEFAULT,
            night_calls: NightCalls::Allowed,
            tablet_hang_up: TabletHangUp::default(),
            language: TabletLanguage::default(),
        }
    }
}

/// The settings that a page saves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsChange {
    pub photo_interval: PhotoInterval,
    pub night_calls: NightCalls,
    #[serde(default)]
    pub tablet_hang_up: TabletHangUp,
    /// Missing from a page opened before this setting, which must not change it.
    pub language: Option<TabletLanguage>,
}

impl From<TabletSettings> for SettingsChange {
    fn from(settings: TabletSettings) -> Self {
        Self {
            photo_interval: settings.photo_interval,
            night_calls: settings.night_calls,
            tablet_hang_up: settings.tablet_hang_up,
            language: Some(settings.language),
        }
    }
}

const AUTOMATIC: &str = "automatic";

/// The language of the tablet's screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabletLanguage {
    /// The tablet's own language.
    #[default]
    Automatic,
    Fixed(Language),
}

impl TabletLanguage {
    fn when_missing() -> Self {
        Self::Fixed(Language::when_missing())
    }

    /// The word in the database, and in the page's list of choices.
    pub fn code(self) -> &'static str {
        match self {
            Self::Automatic => AUTOMATIC,
            Self::Fixed(language) => language.code(),
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        if code == AUTOMATIC {
            Some(Self::Automatic)
        } else {
            Language::from_code(code).map(Self::Fixed)
        }
    }

    /// The language of a tablet whose own is `own`.
    pub fn on_tablet(self, own: Language) -> Language {
        match self {
            Self::Automatic => own,
            Self::Fixed(language) => language,
        }
    }
}

/// Whether the night screen keeps its call buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NightCalls {
    Allowed,
    Hidden,
}

/// Whether the tablet can end a call that the family answered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabletHangUp {
    Allowed,
    /// The screen has no button for it, so that a touch by mistake does not end the call.
    #[default]
    Hidden,
}

/// How long each photo stays, from 10 seconds to a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct PhotoInterval(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("a photo cannot stay {0} seconds")]
pub struct PhotoIntervalError(u32);

impl PhotoInterval {
    pub const DEFAULT: Self = Self(5 * 60);

    pub fn try_from_seconds(seconds: u32) -> Result<Self, PhotoIntervalError> {
        if (10..=24 * 60 * 60).contains(&seconds) {
            Ok(Self(seconds))
        } else {
            Err(PhotoIntervalError(seconds))
        }
    }

    pub fn seconds(self) -> u32 {
        self.0
    }

    pub fn duration(self) -> Duration {
        Duration::from_secs(self.0.into())
    }
}

impl TryFrom<u32> for PhotoInterval {
    type Error = PhotoIntervalError;

    fn try_from(seconds: u32) -> Result<Self, Self::Error> {
        Self::try_from_seconds(seconds)
    }
}

impl From<PhotoInterval> for u32 {
    fn from(interval: PhotoInterval) -> Self {
        interval.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_from_before_the_languages_stays_in_french() {
        let saved = r#"{"photo_interval":300,"night_calls":"Allowed"}"#;
        let settings: TabletSettings = serde_json::from_str(saved).unwrap();
        assert_eq!(settings.language, TabletLanguage::Fixed(Language::French));
        let saved = r#"{"photo_interval":300,"night_calls":"Allowed","language":"Automatic"}"#;
        let settings: TabletSettings = serde_json::from_str(saved).unwrap();
        assert_eq!(settings.language, TabletLanguage::Automatic);
    }

    #[test]
    fn the_codes_are_pinned() {
        for (language, code) in [
            (TabletLanguage::Automatic, "automatic"),
            (TabletLanguage::Fixed(Language::Italian), "it"),
        ] {
            assert_eq!(language.code(), code);
            assert_eq!(TabletLanguage::from_code(code), Some(language));
        }
        assert_eq!(TabletLanguage::from_code("pt"), None);
    }
}
