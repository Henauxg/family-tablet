use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::app_version::AppVersion;
use crate::contact::ContactCard;
use crate::event::Event;
use crate::photo::Photo;
use crate::settings::TabletSettings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TabletId(u32);

impl TabletId {
    pub const fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

/// What the family calls a tablet, such as "Salon".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TabletName(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("a tablet's name has 1 to {} characters", TabletName::MAX_CHARACTERS)]
pub struct TabletNameError;

impl TabletName {
    pub const MAX_CHARACTERS: usize = 30;

    pub fn try_new(text: &str) -> Result<Self, TabletNameError> {
        let text = text.trim();
        if (1..=Self::MAX_CHARACTERS).contains(&text.chars().count()) {
            Ok(Self(text.to_owned()))
        } else {
            Err(TabletNameError)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for TabletName {
    type Error = TabletNameError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_new(&text)
    }
}

impl From<TabletName> for String {
    fn from(name: TabletName) -> Self {
        name.0
    }
}

/// A tablet allowed to show the family's messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tablet {
    pub id: TabletId,
    pub name: Option<TabletName>,
    pub paired_at: Timestamp,
    /// `None` in a browser, and in an app that does not give it.
    pub app_version: Option<AppVersion>,
}

/// What the family set up for the tablet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabletState {
    /// By time.
    pub events: Vec<Event>,
    pub contacts: Vec<ContactCard>,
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
