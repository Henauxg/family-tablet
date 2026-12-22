use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::event::Event;
use crate::photo::Photo;
use crate::settings::TabletSettings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TabletId(u32);

impl TabletId {
    pub fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

/// A tablet allowed to show the family's messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tablet {
    pub id: TabletId,
    pub paired_at: DateTime<Utc>,
}

/// What the family set up for the tablet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabletState {
    /// By time.
    pub events: Vec<Event>,
    pub photos: Vec<Photo>,
    pub settings: TabletSettings,
}

/// What the server sends over the tablet's socket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabletUpdate {
    State(TabletState),
    /// Shows that the connection still works.
    Heartbeat,
}
