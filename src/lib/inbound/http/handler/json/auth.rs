use std::time::Duration;

use crate::{
    domain::channels::{
        models::user::{
            EmailAddressError, GetUserError, GetUserRequest, Password, PasswordError, Session,
            SessionCreateOrGetRequest, UsernameError,
        },
        ports::UserService,
    },
    inbound::http::{
        AppState,
        handler::json::users::UserResponseData,
        response::{ApiError, ApiErrorData, ApiResponseBody, ApiSuccess},
    },
};
use aide::transform::TransformOperation;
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
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, JsonSchema)]
pub struct LoginUserRequestBody {
    #[schemars(example = "yousif0180@gmail.com".to_string())]
    pub email: String,
    #[schemars(example = "Tu89vv66mm".to_string())]
    pub password: String,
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
        .login_user(
            &domain_req,
            SessionCreateOrGetRequest::new(
                DateTime::from(Utc::now()),
                DateTime::from(Utc::now() + Duration::from_secs(60 * 60 * 24 * 7)),
            ),
        )
        .await
        .map_err(ApiError::from)?;

    Ok(ApiSuccess::new(
        StatusCode::OK,
        LoginUserResponseData {
            user_info: UserResponseData::from(&user.0),
            session: SessionResponseData::from(&user.1),
            access_token: user.2.to_string(),
        },
    ))
}

pub fn login_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Create a User.")
        .response::<200, Json<Vec<LoginUserResponseData>>>()
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Invalid Email")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "email address is invalid".to_string(),
                ))
        })
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Required Field")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "(email - password) can't be empty".to_string(),
                ))
        })
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Invalid identity")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "email or password invalid".to_string(),
                ))
        })
}
