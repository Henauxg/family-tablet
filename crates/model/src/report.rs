use jiff::Timestamp;
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

use crate::calls::CallCamera;
use crate::contact::ContactCard;
use crate::event::Event;
use crate::language::Language;
use crate::photo::Photo;
use crate::settings::{NightCalls, TabletHangUp};
use crate::tablet::{TabletId, TabletName};

/// What a tablet has on its screen. The back-end draws the same screen from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabletReport {
    /// Missing in the reports from before the languages.
    #[serde(default = "Language::when_missing")]
    pub language: Language,
    /// The tablet's local time.
    pub time: DateTime,
    pub message: Option<Event>,
    pub photo: Option<Photo>,
    pub contacts: Vec<ContactCard>,
    pub night_calls: NightCalls,
    /// Missing in the reports that the server kept before this setting.
    #[serde(default)]
    pub tablet_hang_up: TabletHangUp,
    pub call: Option<CallReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallReport {
    pub contact: ContactCard,
    pub phase: CallPhase,
    pub phase_start: DateTime,
    pub camera: CallCamera,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallPhase {
    Ringing,
    /// The two sides do not hear each other yet.
    Answered,
    Talking,
    Unanswered,
    /// The call could not be placed.
    Failed,
}

impl TabletReport {
    /// Whether both draw the same screen, whose clock shows no seconds.
    pub fn looks_like(&self, other: &Self) -> bool {
        let minute = |time: DateTime| (time.date(), time.hour(), time.minute());
        let without_time = |report: &Self| Self {
            time: DateTime::default(),
            ..report.clone()
        };
        minute(self.time) == minute(other.time) && without_time(self) == without_time(other)
    }
}

/// A tablet as the live view shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveTablet {
    pub id: TabletId,
    pub name: Option<TabletName>,
    pub status: TabletStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabletStatus {
    NeverSeen,
    Online(TabletReport),
    /// It stopped reporting. `last` is what it showed then.
    Offline {
        since: Timestamp,
        last: TabletReport,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_without_a_language_is_in_french() {
        let saved = r#"{"time":"2026-12-22T14:05:00","message":null,"photo":null,"contacts":[],"night_calls":"Allowed","call":null}"#;
        let report: TabletReport = serde_json::from_str(saved).unwrap();
        assert_eq!(report.language, Language::French);

        let saved = saved.replacen('{', r#"{"language":"German","#, 1);
        let report: TabletReport = serde_json::from_str(&saved).unwrap();
        assert_eq!(report.language, Language::German);
    }
}
