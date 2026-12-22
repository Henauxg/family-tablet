use serde::{Deserialize, Serialize};

/// What one side of a call knows of its connection. It holds no network address.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteReport {
    pub is_connected: bool,
    /// `None` when the browser does not say it.
    pub route: Option<CallRoute>,
    /// The ways to reach this side. Without `Public`, its network lets no direct connection in.
    pub offered: Vec<AddressKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallRoute {
    pub own: AddressKind,
    pub other: AddressKind,
    /// How this side speaks to the other one, or to the relay.
    pub transport: RouteTransport,
}

impl CallRoute {
    pub fn is_relayed(self) -> bool {
        self.own == AddressKind::Relay || self.other == AddressKind::Relay
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AddressKind {
    /// The device's own address, on its network.
    Local,
    /// The address that the internet sees.
    Public,
    Relay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RouteTransport {
    Udp,
    Tcp,
    Tls,
}
