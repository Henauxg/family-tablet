use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::calls::CallCamera;
use crate::contact::ContactCard;
use crate::event::Event;
use crate::photo::Photo;
use crate::settings::NightCalls;
use crate::tablet::{TabletId, TabletName};

/// What a tablet has on its screen. The back-end draws the same screen from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabletReport {
    /// The tablet's local time.
    pub time: NaiveDateTime,
    /// The message on screen, or the agenda's events.
    pub events: Vec<Event>,
    pub photo: Option<Photo>,
    pub contacts: Vec<ContactCard>,
    pub night_calls: NightCalls,
    pub call: Option<CallReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallReport {
    pub contact: ContactCard,
    pub phase: CallPhase,
    pub phase_start: NaiveDateTime,
    pub camera: CallCamera,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallPhase {
    Ringing,
    Talking,
    Unanswered,
    /// The call could not be placed.
    Failed,
}

impl TabletReport {
    /// Whether both draw the same screen, whose clock shows no seconds.
    pub fn looks_like(&self, other: &Self) -> bool {
        let minute = |time: NaiveDateTime| time.and_utc().timestamp().div_euclid(60);
        let without_time = |report: &Self| Self {
            time: NaiveDateTime::default(),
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
        since: DateTime<Utc>,
        last: TabletReport,
    },
}
