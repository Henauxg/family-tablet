//! Random secrets given to browsers. The database keeps only their hashes.

use std::fmt::Write;

use sha2::{Digest, Sha256};

/// Without I, O, 0 and 1, which look alike.
const CODE_LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const PAIRING_CODE_LENGTH: usize = 8;
const INVITATION_CODE_LENGTH: usize = 16;
const TOKEN_BYTES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretHash([u8; 32]);

impl SecretHash {
    pub fn of(secret: &str) -> Self {
        Self(Sha256::digest(secret.as_bytes()).into())
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// A token no one can guess, for a cookie.
pub fn random_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0; TOKEN_BYTES];
    getrandom::fill(&mut bytes)?;
    Ok(hexadecimal(&bytes))
}

pub fn hexadecimal(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(2 * bytes.len());
    for byte in bytes {
        // Writing to a `String` cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// A code short enough to type on the tablet.
pub fn random_pairing_code() -> Result<String, getrandom::Error> {
    random_code::<PAIRING_CODE_LENGTH>()
}

/// A code for a link that works for hours.
pub fn random_invitation_code() -> Result<String, getrandom::Error> {
    random_code::<INVITATION_CODE_LENGTH>()
}

fn random_code<const LENGTH: usize>() -> Result<String, getrandom::Error> {
    let mut bytes = [0; LENGTH];
    getrandom::fill(&mut bytes)?;
    let letters = bytes
        .iter()
        .filter_map(|byte| CODE_LETTERS.get(usize::from(byte % 32)));
    Ok(letters.copied().map(char::from).collect())
}

/// The code as the functions above write it, however it was typed.
pub fn normalized_code(typed: &str) -> String {
    typed
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_long_and_differ() {
        let token = random_token().unwrap();
        assert_eq!(token.len(), 64);
        assert_ne!(token, random_token().unwrap());
        assert_eq!(random_pairing_code().unwrap().len(), 8);
        assert_eq!(random_invitation_code().unwrap().len(), 16);
    }

    #[test]
    fn a_code_reads_the_same_however_it_is_typed() {
        assert_eq!(normalized_code(" abcd-efg2 "), "ABCDEFG2");
    }
}
