use std::time::Duration;

use crate::{
    domain::channels::{
        models::user::{
            EmailAddressError, GetUserError, GetUserRequest, Password, PasswordError, Session,
            SessionCreateRequest, Token, UsernameError,
        },
        ports::UserService,
    },
    inbound::http::{
        AppState,
        handler::users::UserResponseData,
        response::{ApiError, ApiSuccess},
    },
};
use axum::{Json, extract::State, http::StatusCode};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct SessionResponseData {
    id: i64,
    user_id: i64,
    session_token: String,
    created_at: String,
    expires_at: String,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct LoginUserRequestBody {
    email: String,
    password: String,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct LoginUserResponseData {
    user_info: UserResponseData,
    session: SessionResponseData,
    access_token: String,
}

impl From<&Session> for SessionResponseData {
    fn from(val: &Session) -> Self {
        Self {
            created_at: val.created_at().to_rfc2822(),
            expires_at: val.expires_at().to_rfc2822(),
            id: *val.id(),
            session_token: val.session_token().to_string(),
            user_id: *val.user_id(),
        }
    }
}
impl From<GetUserError> for ApiError {
    fn from(value: GetUserError) -> Self {
        let msg = match &value {
            GetUserError::InvalidIdentity => "Invalid identity".to_string(),
            GetUserError::NotFound => "User not found".to_string(),
            GetUserError::Unknown(v) => v.to_string(),
        };
        match value {
            _ => Self::UnprocessableEntity(msg),
        }
    }
}
#[derive(Debug, Clone, Error)]
enum ParseLoginUserRequestError {
    #[error(transparent)]
    EmailAddress(#[from] EmailAddressError),
    #[error(transparent)]
    UsernameError(#[from] UsernameError),
    #[error(transparent)]
    PasswordError(#[from] PasswordError),
}
impl From<ParseLoginUserRequestError> for ApiError {
    fn from(value: ParseLoginUserRequestError) -> Self {
        let msg = match &value {
            ParseLoginUserRequestError::EmailAddress(email) => {
                format!("email address {} is invalid", email)
            }
            ParseLoginUserRequestError::UsernameError(_) => "Username can't be empty".to_string(),
            ParseLoginUserRequestError::PasswordError(_) => "Password is invalid".to_string(),
        };
        Self::UnprocessableEntity(msg)
    }
}

impl LoginUserRequestBody {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(&self) -> Result<GetUserRequest, ParseLoginUserRequestError> {
        let password = Password::new(&self.password)?;
        Ok(GetUserRequest::new(self.email.clone(), password))
    }
}

/// Login [User] and Create new [Session].
///
/// # Responses
///
/// - 400 Ok: the [User] was successfully Login.
/// - 422 Unprocessable entity: An [User] with the same name already exists.
/// - 422 Unprocessable entity: An [User] with the same name already exists.
pub async fn login_user<UB: UserService>(
    State(state): State<AppState<UB>>,
    Json(body): Json<LoginUserRequestBody>,
) -> Result<ApiSuccess<LoginUserResponseData>, ApiError> {
    let domain_req = body.try_into_domain()?;
    let user = state
        .user_service
        .get_user(&domain_req)
        .await
        .map_err(ApiError::from)?;
    let session = state
        .user_service
        .get_or_create_session(&SessionCreateRequest::new(
            *user.id(),
            Token::new("session_token").unwrap(),
            DateTime::from(Utc::now()),
            DateTime::from(Utc::now() + Duration::from_secs(60 * 60 * 24 * 7)),
        ))
        .await
        .map_err(ApiError::from)?;
    let access_token = self
        .auth_token
        .generate_access_token(user.id())
        .await
        .map_err(|err| GetUserError::Unknown(Box::new(err)))?;
    Ok(ApiSuccess::new(
        StatusCode::OK,
        LoginUserResponseData {
            user_info: UserResponseData::from(&user),
            session: SessionResponseData::from(&session),
            access_token: user.1.to_string(),
        },
    ))
}
