use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::Error};

pub fn hash_password(password: &str) -> Result<String, String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| error.to_string())
}

pub fn verify_password(password: &str, encoded_hash: &str) -> Result<bool, String> {
    let hash = PasswordHash::new(encoded_hash).map_err(|error| error.to_string())?;

    match Argon2::default().verify_password(password.as_bytes(), &hash) {
        Ok(()) => Ok(true),
        Err(Error::PasswordInvalid) => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::{hash_password, verify_password};

    #[test]
    fn verifies_only_the_password_used_to_create_the_hash() {
        let hash = hash_password("correct horse battery staple").unwrap();

        assert!(verify_password("correct horse battery staple", &hash).unwrap());
        assert!(!verify_password("wrong password", &hash).unwrap());
    }

    #[test]
    fn rejects_malformed_hashes() {
        assert!(verify_password("password", "not-a-phc-hash").is_err());
    }
}
