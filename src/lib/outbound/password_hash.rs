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
        let salt = SaltString::new(&self.salt_str).unwrap();
        argon2.hash_password(pass.as_ref(), &salt).unwrap();
        Ok(pass.clone())
    }
    async fn verify(&self, _: Password) -> Result<bool, PasswordHashingError> {
        Ok(true)
    }
}
