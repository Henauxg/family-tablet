use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::contact::ContactName;
use crate::tablet::{TabletId, TabletName};

/// A call from a tablet, once it is over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastCall {
    pub tablet: TabletId,
    pub tablet_name: Option<TabletName>,
    pub contact: ContactName,
    pub rang_at: DateTime<Utc>,
    /// How long the two sides talked, if they did.
    pub talk_seconds: Option<u32>,
    pub ending: CallEnding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallEnding {
    /// The tablet stopped before anyone answered.
    Abandoned,
    Declined,
    Unanswered,
    /// The family answered, and the two sides could not reach each other.
    Unconnected,
    TabletHungUp,
    FamilyHungUp,
}

impl CallEnding {
    pub const ALL: [Self; 6] = [
        Self::Abandoned,
        Self::Declined,
        Self::Unanswered,
        Self::Unconnected,
        Self::TabletHungUp,
        Self::FamilyHungUp,
    ];
}
