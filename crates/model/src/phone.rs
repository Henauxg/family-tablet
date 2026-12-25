use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::app_version::AppVersion;

/// What the Android app needs to receive this family's calls from Firebase. None of it is secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirebaseOptions {
    pub project_id: String,
    pub app_id: String,
    pub api_key: String,
    pub sender_id: String,
}

/// What Firebase calls the app on one phone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneRegistration {
    pub installation_id: String,
}

/// One sign-in of the app on a phone. It is the hash of the session's token, which opens nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneId(pub String);

/// A phone that rings for the family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyPhone {
    pub id: PhoneId,
    pub owner: String,
    /// `None` before 0.2.2: the app did not give it.
    pub app_version: Option<AppVersion>,
    /// `None` until the phone speaks to a server that keeps it.
    pub last_contact: Option<Timestamp>,
}

impl FamilyPhone {
    /// The app speaks to the server at least once a day. After this silence, the phone is off or no
    /// longer has the app, and the family can remove it.
    pub const GONE_AFTER: SignedDuration = SignedDuration::from_hours(48);
}

/// The Android app that the server gives. Another hash is another version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneApp {
    pub sha256: String,
    /// The date of the file. `None` when the server's computer does not give it.
    pub installed_at: Option<Timestamp>,
}
