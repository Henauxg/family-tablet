use serde::{Deserialize, Serialize};
use thiserror::Error;

/// What a new password must have. A page can tick each one off as the person types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordRule {
    Length,
    Uppercase,
    Lowercase,
    Digit,
    /// Anything that is no letter and no digit, such as a space.
    Sign,
}

impl PasswordRule {
    pub const ALL: [Self; 5] = [
        Self::Length,
        Self::Uppercase,
        Self::Lowercase,
        Self::Digit,
        Self::Sign,
    ];

    pub fn accepts(self, password: &str) -> bool {
        match self {
            Self::Length => password.chars().count() >= NewPassword::MIN_CHARACTERS,
            Self::Uppercase => password.chars().any(char::is_uppercase),
            Self::Lowercase => password.chars().any(char::is_lowercase),
            Self::Digit => password.chars().any(|c| c.is_ascii_digit()),
            Self::Sign => password.chars().any(|c| !c.is_alphanumeric()),
        }
    }
}

/// A password that someone chooses, which follows the rules. It has no `Debug`, as `Credentials`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct NewPassword(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NewPasswordError {
    #[error(
        "the password needs at least {} characters, with an uppercase letter, a lowercase letter, a digit, and a sign or a space",
        NewPassword::MIN_CHARACTERS
    )]
    Weak,
    #[error("the password is too long")]
    TooLong,
}

impl NewPassword {
    pub const MIN_CHARACTERS: usize = 20;
    /// Keeps a request from hashing a huge text.
    pub const MAX_BYTES: usize = 256;

    pub fn try_new(text: String) -> Result<Self, NewPasswordError> {
        if text.len() > Self::MAX_BYTES {
            Err(NewPasswordError::TooLong)
        } else if PasswordRule::ALL.iter().all(|rule| rule.accepts(&text)) {
            Ok(Self(text))
        } else {
            Err(NewPasswordError::Weak)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for NewPassword {
    type Error = NewPasswordError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::try_new(text)
    }
}

impl From<NewPassword> for String {
    fn from(password: NewPassword) -> Self {
        password.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(text: &str) -> Option<NewPasswordError> {
        NewPassword::try_new(text.to_owned()).err()
    }

    #[test]
    fn a_password_that_misses_one_rule_is_refused() {
        assert_eq!(error("Vacances à la mer 47"), None);
        assert_eq!(error("Tambour-Cerise-Nuage-Lilas-Pont-47"), None);
        for weak in [
            "Vacances à la mer 4",
            "vacances à la mer 47",
            "VACANCES À LA MER 47",
            "Vacances à la mer bleue",
            "VacancesÀLaMerBleue47",
        ] {
            assert_eq!(error(weak), Some(NewPasswordError::Weak), "{weak}");
        }
        let long = "Vacances à la mer 47".repeat(20);
        assert_eq!(error(&long), Some(NewPasswordError::TooLong));
    }

    #[test]
    fn a_weak_password_is_refused_as_it_is_read() {
        assert!(serde_json::from_str::<NewPassword>(r#""Vacances à la mer 47""#).is_ok());
        assert!(serde_json::from_str::<NewPassword>(r#""four random words here""#).is_err());
    }
}
