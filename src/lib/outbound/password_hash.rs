use crate::domain::channels::{
    models::user::{Password, PasswordHashingError},
    ports::UserPasswordHasher,
};

#[derive(Clone)]
pub struct PasswordHash;
impl PasswordHash {
    pub fn new() -> Self {
        Self
    }
}

impl UserPasswordHasher for PasswordHash {
    async fn hash(&self, pass: &Password) -> Result<Password, PasswordHashingError> {
        Ok(pass.clone())
    }
    async fn verify(&self, pass: Password) -> Result<bool, PasswordHashingError> {
        Ok(true)
    }
}
