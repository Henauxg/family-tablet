use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EventId(u32);

impl EventId {
    pub fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    /// The name of the family member who wrote it.
    pub author: String,
    pub draft: EventDraft,
}

/// What a family member fills in. Its times are the tablet's local time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventDraft {
    pub text: EventText,
    /// The day it is about.
    pub day: NaiveDate,
    pub display: DisplayPeriod,
}

/// A text that fits on the tablet in large letters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct EventText(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EventTextError {
    #[error("the text is empty")]
    Empty,
    #[error("the text is longer than {} characters", EventText::MAX_CHARACTERS)]
    TooLong,
}

impl EventText {
    pub const MAX_CHARACTERS: usize = 95;

    /// Takes the text on one line, without the spaces around it.
    pub fn try_new(text: &str) -> Result<Self, EventTextError> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let text = words.join(" ");
        match text.chars().count() {
            0 => Err(EventTextError::Empty),
            1..=Self::MAX_CHARACTERS => Ok(Self(text)),
            _ => Err(EventTextError::TooLong),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for EventText {
    type Error = EventTextError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_new(&text)
    }
}

impl From<EventText> for String {
    fn from(text: EventText) -> Self {
        text.0
    }
}

/// When a message is on the screen. It ends after it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawDisplayPeriod", into = "RawDisplayPeriod")]
pub struct DisplayPeriod {
    appears_at: NaiveDateTime,
    disappears_at: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the message disappears before it appears")]
pub struct DisplayPeriodError;

#[derive(Serialize, Deserialize)]
struct RawDisplayPeriod {
    appears_at: NaiveDateTime,
    disappears_at: NaiveDateTime,
}

impl DisplayPeriod {
    pub fn try_new(
        appears_at: NaiveDateTime,
        disappears_at: NaiveDateTime,
    ) -> Result<Self, DisplayPeriodError> {
        if appears_at < disappears_at {
            Ok(Self {
                appears_at,
                disappears_at,
            })
        } else {
            Err(DisplayPeriodError)
        }
    }

    pub fn appears_at(self) -> NaiveDateTime {
        self.appears_at
    }

    pub fn disappears_at(self) -> NaiveDateTime {
        self.disappears_at
    }

    pub fn contains(self, now: NaiveDateTime) -> bool {
        (self.appears_at..self.disappears_at).contains(&now)
    }
}

impl TryFrom<RawDisplayPeriod> for DisplayPeriod {
    type Error = DisplayPeriodError;

    fn try_from(raw: RawDisplayPeriod) -> Result<Self, Self::Error> {
        Self::try_new(raw.appears_at, raw.disappears_at)
    }
}

impl From<DisplayPeriod> for RawDisplayPeriod {
    fn from(period: DisplayPeriod) -> Self {
        Self {
            appears_at: period.appears_at,
            disappears_at: period.disappears_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAFT: &str = r#"{"text":"Marie vient te voir.","day":"2026-12-22","display":{"appears_at":"2026-12-22T12:00:00","disappears_at":"2026-12-22T17:00:00"}}"#;

    #[test]
    fn the_format_is_pinned() {
        let draft: EventDraft = serde_json::from_str(DRAFT).unwrap();
        assert_eq!(serde_json::to_string(&draft).unwrap(), DRAFT);
    }

    #[test]
    fn a_text_is_checked_as_it_is_read() {
        assert_eq!(
            EventText::try_new("  Bonjour \n Camille ")
                .unwrap()
                .as_str(),
            "Bonjour Camille"
        );
        assert_eq!(EventText::try_new(" \n "), Err(EventTextError::Empty));
        assert!(EventText::try_new(&"é".repeat(95)).is_ok());
        assert_eq!(
            EventText::try_new(&"é".repeat(96)),
            Err(EventTextError::TooLong)
        );
        assert!(serde_json::from_str::<EventText>(r#""""#).is_err());
    }

    #[test]
    fn a_period_ends_after_it_starts() {
        let reversed = DRAFT.replace("2026-12-22T17", "2026-12-22T11");
        assert!(serde_json::from_str::<EventDraft>(&reversed).is_err());

        let period = serde_json::from_str::<EventDraft>(DRAFT).unwrap().display;
        assert!(period.contains(period.appears_at()));
        assert!(!period.contains(period.disappears_at()));
    }
}
