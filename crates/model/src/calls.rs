use serde::{Deserialize, Serialize};

use crate::tablet::{TabletId, TabletName};

/// What the tablet's page opens one phone call with. It has no `Debug`, so that no log shows it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallToken {
    pub token: String,
}

/// Whether the server can call phones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhoneService {
    Ready,
    NotSetUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CallId(u32);

impl CallId {
    pub fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

/// A call that rings on the pages of a family member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncomingCall {
    pub id: CallId,
    pub tablet: TabletId,
    pub tablet_name: Option<TabletName>,
}

/// Whether the family sees who calls from the tablet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallCamera {
    On,
    Off,
}

/// What the server tells a page during its call. The call ends when either side closes its socket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallUpdate {
    Heartbeat,
    /// Both sides are there, and connect to each other.
    Answered(CallCamera),
    /// From the other side.
    Signal(CallSignal),
    Unanswered,
    /// The contact has no account, but has a phone.
    UsePhone,
    /// The contact has neither.
    Unreachable,
}

/// What the two sides of a call say to connect directly, as WebRTC writes it. The tablet offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallSignal {
    Offer(String),
    Answer(String),
    Candidate(String),
}
