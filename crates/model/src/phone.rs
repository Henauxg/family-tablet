use serde::{Deserialize, Serialize};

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

/// The Android app that the server gives. Another hash is another version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhoneApp {
    pub sha256: String,
}
