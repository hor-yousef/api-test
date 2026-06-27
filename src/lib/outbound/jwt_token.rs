use crate::domain::channels::{
    models::user::{AuthenticationTokenError, Token, User},
    ports::AuthenticationToken,
};

#[derive(Clone)]
pub struct JWTTokenAuthentication {}
impl AuthenticationToken for JWTTokenAuthentication {
    async fn generate_access_token(&self, user: &User) -> Result<Token, AuthenticationTokenError> {
        Ok(Token::new("").unwrap())
    }
    async fn generate_refresh_token(&self, user: &User) -> Result<Token, AuthenticationTokenError> {
        Ok(Token::new("").unwrap())
    }
    async fn validate_refresh_token(
        &self,
        token: &Token,
    ) -> Result<User, AuthenticationTokenError> {
        todo!()
    }
}
