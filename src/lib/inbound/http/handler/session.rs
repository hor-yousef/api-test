use axum::{Json, extract::State, http::StatusCode};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::user::{GetSessionError, Token, TokenError},
        ports::UserService,
    },
    inbound::http::{
        AppState,
        response::{ApiError, ApiSuccess},
    },
};

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct RefreshTokenRequest {
    refresh_token: String,
}
impl RefreshTokenRequest {
    pub fn try_into_domain(&self) -> Result<Token, ParseGetSessionError> {
        Token::new(&self.refresh_token).map_err(|err| ParseGetSessionError::TokenError(err))
    }
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct RefreshTokenResponse {
    access_token: String,
}

impl From<&Token> for RefreshTokenResponse {
    fn from(value: &Token) -> Self {
        RefreshTokenResponse {
            access_token: value.to_string(),
        }
    }
}
impl Token {
    pub fn try_into_domain(raw: String) -> Result<Token, TokenError> {
        Token::new(&raw)
    }
}

#[derive(Debug, Error)]
pub enum ParseGetSessionError {
    #[error(transparent)]
    TokenError(#[from] TokenError),
}
impl From<ParseGetSessionError> for ApiError {
    fn from(value: ParseGetSessionError) -> Self {
        match &value {
            ParseGetSessionError::TokenError(err) => ApiError::UnprocessableEntity(err.to_string()),
        }
    }
}
impl From<GetSessionError> for ApiError {
    fn from(value: GetSessionError) -> Self {
        match &value {
            GetSessionError::FailToGenerateToken => ApiError::UnprocessableEntity(
                "Fail to generate token, please try again".to_string(),
            ),
            GetSessionError::InvalidRefreshToken => ApiError::Unauthorized(
                "Invalid refresh token, Login again to get valid token".to_string(),
            ),
            GetSessionError::Unknown(_) => {
                ApiError::InternalServerError("Internal Error".to_string())
            }
        }
    }
}
pub async fn refresh_token<UB: UserService>(
    State(state): State<AppState<UB>>,
    Json(body): Json<RefreshTokenRequest>,
) -> Result<ApiSuccess<RefreshTokenResponse>, ApiError> {
    let req = body.try_into_domain()?;
    match state
        .user_service
        .refresh_token(&req)
        .await
        .map_err(ApiError::from)
    {
        Err(err) => Err(err),
        Ok(data) => Ok(ApiSuccess::new(
            StatusCode::OK,
            RefreshTokenResponse {
                access_token: data.to_string(),
            },
        )),
    }
}
