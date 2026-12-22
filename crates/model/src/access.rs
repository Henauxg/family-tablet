use serde::{Deserialize, Serialize};

/// What a family member signs in with. It has no `Debug`, so that no log can show the password.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    pub name: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub name: String,
}

/// The short-lived code that connects a tablet. It has no `Debug`, as `Credentials`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingCode {
    pub code: String,
}
