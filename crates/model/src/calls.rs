use serde::{Deserialize, Serialize};

/// What the tablet's page opens one phone call with. It has no `Debug`, so that no log shows it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallToken {
    pub token: String,
}

/// Whether the server can place calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallService {
    Ready,
    NotSetUp,
}
