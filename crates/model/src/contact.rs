use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::access::MemberId;
use crate::face_frame::FaceFrame;

/// More would make the buttons too small to read and touch.
pub const MAX_CONTACTS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContactId(u32);

impl ContactId {
    pub fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

/// Someone the tablet can call, as the family sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub id: ContactId,
    pub draft: ContactDraft,
    pub face: Option<FaceVersion>,
    /// What the face shows of the whole photo. `None` when the server has no whole photo.
    pub frame: Option<FaceFrame>,
}

/// What the family writes about a contact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactDraft {
    pub name: ContactName,
    /// Whose pages ring.
    pub member: MemberId,
}

/// What the tablet knows of a contact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactCard {
    pub id: ContactId,
    pub name: ContactName,
    pub face: Option<FaceVersion>,
}

impl From<Contact> for ContactCard {
    fn from(contact: Contact) -> Self {
        Self {
            id: contact.id,
            name: contact.draft.name,
            face: contact.face,
        }
    }
}

/// Counts the photos a contact had, so that each one has its own address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceVersion(u32);

impl FaceVersion {
    pub fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

/// A name short enough for a button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ContactName(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("a contact's name has 1 to {} characters", ContactName::MAX_CHARACTERS)]
pub struct ContactNameError;

impl ContactName {
    pub const MAX_CHARACTERS: usize = 16;

    pub fn try_new(text: &str) -> Result<Self, ContactNameError> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let text = words.join(" ");
        if (1..=Self::MAX_CHARACTERS).contains(&text.chars().count()) {
            Ok(Self(text))
        } else {
            Err(ContactNameError)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ContactName {
    type Error = ContactNameError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_new(&text)
    }
}

impl From<ContactName> for String {
    fn from(name: ContactName) -> Self {
        name.0
    }
}
