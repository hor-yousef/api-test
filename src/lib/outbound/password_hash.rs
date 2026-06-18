use crate::domain::channels::{
    models::user::{Password, PasswordHashingError},
    ports::UserPasswordHasher,
};
use argon2::password_hash::{PasswordHash as Argon2PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};

#[derive(Clone)]
pub struct PasswordHash {
    salt_str: String,
}
impl PasswordHash {
    pub fn new(hash: String) -> Self {
        Self { salt_str: hash }
    }
}

impl UserPasswordHasher for PasswordHash {
    async fn hash(&self, pass: &Password) -> Result<Password, PasswordHashingError> {
        let argon2 = Argon2::default();
        let salt = SaltString::from_b64(&self.salt_str).map_err(|err| {
            tracing::debug!("error while creating salt {}", err);
            PasswordHashingError
        })?;
        let hash_password = argon2
            .hash_password(pass.to_string().as_bytes(), &salt)
            .map_err(|err| {
                tracing::debug!("error while encrypt password {}", err);
                PasswordHashingError
            })?;

        let pwd = Password::new(&hash_password.to_string()).map_err(|_| PasswordHashingError)?;
        tracing::debug!("hashed password generated");
        Ok(pwd)
    }
    async fn verify(&self, pass: Password, hash: Password) -> Result<bool, PasswordHashingError> {
        let argon2 = Argon2::default();
        let tmp = hash.to_string();
        let parsed_hash = Argon2PasswordHash::new(&tmp).map_err(|err| {
            tracing::debug!("error while parsing hashed password {}", err);
            PasswordHashingError
        })?;

        argon2
            .verify_password(&pass.to_string().as_bytes(), &parsed_hash)
            .map(|_| true)
            .map_err(|err| {
                tracing::debug!("error while verifying password {}", err);
                PasswordHashingError
            })
    }
}
