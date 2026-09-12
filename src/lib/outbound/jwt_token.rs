use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::domain::channels::{
    models::user::{AuthenticationTokenError, Token},
    ports::AuthenticationToken,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,
    pub sub2: i32,
    pub exp: usize,
    pub iat: usize,
}
#[derive(Clone)]
pub struct JWTTokenAuthentication {
    secret_str: String,
}

impl JWTTokenAuthentication {
    pub fn new(sec: String) -> Self {
        Self { secret_str: sec }
    }
}

impl AuthenticationToken for JWTTokenAuthentication {
    async fn generate_access_token(
        &self,
        user_id: &i64,
        session_id: &i32,
    ) -> Result<Token, AuthenticationTokenError> {
        let now = Utc::now();
        let claims = Claims {
            exp: (now + Duration::minutes(15)).timestamp() as usize,
            iat: now.timestamp() as usize,
            sub: user_id.clone(),
            sub2: session_id.clone(),
        };
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret_str.as_bytes()),
        )
        .map_err(|err| AuthenticationTokenError::Unknown(Box::new(err)))?;
        Token::new(&token).map_err(|err| AuthenticationTokenError::Unknown(Box::new(err)))
    }

    async fn generate_refresh_token(&self) -> Result<Token, AuthenticationTokenError> {
        let mut bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        Token::new(&URL_SAFE_NO_PAD.encode(bytes))
            .map_err(|err| AuthenticationTokenError::Unknown(Box::new(err)))
    }
    async fn verify_access_token(
        &self,
        token: &Token,
    ) -> Result<(i64, i32), AuthenticationTokenError> {
        let validation = jsonwebtoken::Validation::default();
        let decoded = jsonwebtoken::decode::<Claims>(
            token.as_str(),
            &jsonwebtoken::DecodingKey::from_secret(self.secret_str.as_bytes()),
            &validation,
        );
        match decoded {
            Ok(val) => Ok((val.claims.sub, val.claims.sub2)),
            Err(err) => Err(AuthenticationTokenError::Unknown(Box::new(err))),
        }
    }
}
