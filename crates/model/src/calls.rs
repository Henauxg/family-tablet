use serde::{Deserialize, Serialize};

use crate::call_route::RouteReport;
use crate::tablet::{TabletId, TabletName};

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

/// A server that helps the two sides of a call to reach each other, as WebRTC describes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IceServer {
    pub urls: Vec<String>,
    pub username: Option<String>,
    pub credential: Option<String>,
}

/// What a page tells the server during its call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallMessage {
    /// For the other side.
    Signal(CallSignal),
    /// For the server's log, once connected and at each change.
    Route(RouteReport),
}

/// What the server tells a page during its call. The call ends when either side closes its socket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallUpdate {
    Heartbeat,
    /// Both sides are there, and connect to each other: directly, or else through these servers.
    Answered(Vec<IceServer>),
    /// From the other side.
    Signal(CallSignal),
    Unanswered,
    /// The family removed the contact.
    NoContact,
}

/// What the two sides of a call say to each other through the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallSignal {
    /// How the tablet can connect directly, as WebRTC writes it. The family answers it.
    Offer(String),
    Answer(String),
    Candidate(String),
    /// From the family, it asks to turn the tablet's camera on or off. From the tablet, it says
    /// how the camera now is.
    Camera(CallCamera),
}
