use anyhow::ensure;
use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{Error, PasswordHasher, PasswordVerifier};

const MIN_CHARACTERS: usize = 12;
/// Keeps a request from hashing a huge text.
pub const MAX_BYTES: usize = 256;

pub fn check_strength(password: &str) -> anyhow::Result<()> {
    ensure!(
        password.chars().count() >= MIN_CHARACTERS,
        "the password needs at least {MIN_CHARACTERS} characters, such as four random words"
    );
    ensure!(password.len() <= MAX_BYTES, "the password is too long");
    Ok(())
}

/// Hashes with Argon2id and a random salt. It is slow on purpose.
pub fn hash(password: &str) -> Result<String, Error> {
    let hash: PasswordHash = Argon2::default().hash_password(password.as_bytes())?;
    Ok(hash.to_string())
}

pub fn verify(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_password_passes() {
        let hash = hash("four random words here").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify("four random words here", &hash));
        assert!(!verify("four random words Here", &hash));
        assert!(!verify("four random words here", "not a hash"));
    }

    #[test]
    fn a_short_password_is_refused() {
        assert!(check_strength("elevenchars").is_err());
        assert!(check_strength("twelve chars").is_ok());
    }
}
