use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::access::MemberId;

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
}

/// What the family writes about a contact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactDraft {
    pub name: ContactName,
    /// Whose pages ring. It comes before the phone.
    pub member: Option<MemberId>,
    pub phone: Option<PhoneNumber>,
}

/// What the tablet knows of a contact: never the number.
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

/// A phone number in the international form, such as `+33612345678`. Its `Debug` hides it, so that
/// no log shows it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PhoneNumber(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PhoneNumberError {
    #[error("this is not a phone number")]
    Unreadable,
    #[error("this French number is incomplete, or is a special number")]
    NotFrenchLine,
}

impl PhoneNumber {
    const FRANCE: &str = "33";
    const FRENCH_DIGITS: usize = 9;

    /// Reads a number as people write it. Without a country, it is French.
    pub fn try_new(text: &str) -> Result<Self, PhoneNumberError> {
        let compact: String = text
            .replace("(0)", "")
            .chars()
            .filter(|character| !character.is_whitespace() && !".-()/".contains(*character))
            .collect();
        let digits = if let Some(digits) = compact
            .strip_prefix('+')
            .or_else(|| compact.strip_prefix("00"))
        {
            digits.to_owned()
        } else if let Some(national) = compact.strip_prefix('0') {
            format!("{}{national}", Self::FRANCE)
        } else {
            return Err(PhoneNumberError::Unreadable);
        };
        let is_number = digits.bytes().all(|digit| digit.is_ascii_digit())
            && (8..=15).contains(&digits.len())
            && !digits.starts_with('0');
        if !is_number {
            return Err(PhoneNumberError::Unreadable);
        }
        if let Some(national) = digits.strip_prefix(Self::FRANCE) {
            // Numbers in 08 can cost several euros.
            let is_line =
                national.len() == Self::FRENCH_DIGITS && !national.starts_with(['0', '8']);
            if !is_line {
                return Err(PhoneNumberError::NotFrenchLine);
            }
        }
        Ok(Self(format!("+{digits}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// As people in France write it, such as `06 12 34 56 78`. Another country's stays as it is.
    pub fn readable(&self) -> String {
        let french = self
            .0
            .strip_prefix('+')
            .and_then(|digits| digits.strip_prefix(Self::FRANCE));
        let Some(national) = french else {
            return self.0.clone();
        };
        let mut readable = String::from("0");
        for (index, digit) in national.chars().enumerate() {
            if index % 2 == 1 {
                readable.push(' ');
            }
            readable.push(digit);
        }
        readable
    }
}

impl fmt::Debug for PhoneNumber {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PhoneNumber(hidden)")
    }
}

impl TryFrom<String> for PhoneNumber {
    type Error = PhoneNumberError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_new(&text)
    }
}

impl From<PhoneNumber> for String {
    fn from(number: PhoneNumber) -> Self {
        number.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_read_as_people_write_them() {
        for text in [
            "0612345678",
            "06 12 34 56 78",
            "06.12.34.56.78",
            "+33 6 12 34 56 78",
            "+33 (0)6 12 34 56 78",
            "0033612345678",
        ] {
            let number = PhoneNumber::try_new(text).unwrap();
            assert_eq!(number.as_str(), "+33612345678", "{text}");
            assert_eq!(number.readable(), "06 12 34 56 78");
        }
        let belgian = PhoneNumber::try_new("+32 470 12 34 56").unwrap();
        assert_eq!(belgian.readable(), "+32470123456");
    }

    #[test]
    fn other_numbers_are_refused() {
        for text in [
            "",
            "612345678",
            "Marie",
            "+0612345678",
            "06 12 34 56 7x",
            "+1234",
        ] {
            assert_eq!(
                PhoneNumber::try_new(text),
                Err(PhoneNumberError::Unreadable),
                "{text}"
            );
        }
        for text in [
            "0899123456",
            "3600",
            "06 12 34 56",
            "06 12 34 56 78 9",
            "0800123456",
        ] {
            assert!(PhoneNumber::try_new(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_log_never_shows_a_number() {
        let number = PhoneNumber::try_new("0612345678").unwrap();
        assert!(!format!("{number:?}").contains("12"));
    }
}
