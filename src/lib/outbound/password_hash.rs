use crate::domain::channels::{
    models::user::{Password, PasswordHashingError},
    ports::UserPasswordHasher,
};
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHasher};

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

        tracing::debug!("PWD ID {}", &hash_password);
        let pwd = Password::new(&hash_password.to_string()).map_err(|_| PasswordHashingError)?;
        Ok(pwd)
    }
    async fn verify(&self, _: Password) -> Result<bool, PasswordHashingError> {
        Ok(true)
    }
}
