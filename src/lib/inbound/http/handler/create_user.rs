use axum::{Json, extract::State, http::StatusCode};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::channel::ChannelErrorRequest,
        models::user::{
            CreateUserError, CreateUserSessionError, EmailAddress, EmailAddressError, FirstName,
            FirstNameError, GetUserError, GetUserRequest, LastName, Password, PasswordError,
            PasswordHashingError, Session, SessionCreateRequest, Token, User, UserCreateRequest,
            Username, UsernameError,
        },
        ports::UserService,
    },
    inbound::http::{
        AppState,
        handler::get_users::UserResponseData,
        response::{ApiError, ApiSuccess},
    },
};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CreateUserRequestBody {
    pub first_name: String,
    pub last_name: Option<String>,
    pub email: String,
    pub password: String,
    pub username: String,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct CreateUserResponseData {
    pub id: i64,
    pub username: String,
    pub first_name: String,
    pub last_name: Option<String>,
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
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

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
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
impl From<&User> for CreateUserResponseData {
    fn from(value: &User) -> Self {
        Self {
            first_name: value.first_name().to_string(),
            last_name: Some(value.last_name().to_string()),
            email: value.email().to_string(),
            id: value.id(),
            username: value.username().to_string(),
            password: value.password().to_string(),
        }
    }
}

impl From<GetUserError> for ApiError {
    fn from(value: GetUserError) -> Self {
        let msg = match &value {
            GetUserError::NotFound => "User not found".to_string(),
            GetUserError::Unknown(v) => v.to_string(),
        };
        match value {
            _ => Self::UnprocessableEntity(msg),
        }
    }
}
#[derive(Debug, Clone, Error)]
enum ParseCreateUserRequestError {
    #[error(transparent)]
    EmailAddress(#[from] EmailAddressError),
    #[error(transparent)]
    FirstName(#[from] FirstNameError),
    #[error(transparent)]
    PasswordError(#[from] PasswordError),
    #[error(transparent)]
    PasswordHashingError(#[from] PasswordHashingError),
    #[error(transparent)]
    UsernameError(#[from] UsernameError),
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

impl From<CreateUserError> for ApiError {
    fn from(value: CreateUserError) -> Self {
        match value {
            CreateUserError::DuplicatedEmail { email } => Self::UnprocessableEntity(
                format!("this mail already register {}", email).to_string(),
            ),
            CreateUserError::DuplicatedUsername { username } => Self::UnprocessableEntity(
                format!("this username already register {}", username).to_string(),
            ),
            CreateUserError::Unknown(cause) => {
                tracing::error!("{:?}", cause);
                ApiError::InternalServerError(cause.to_string())
            }
        }
    }
}
impl From<ChannelErrorRequest> for ApiError {
    fn from(value: ChannelErrorRequest) -> Self {
        match value {
            ChannelErrorRequest::NotAllowed => {
                Self::UnprocessableEntity(format!("not allow to access this resource").to_string())
            }
            ChannelErrorRequest::Duplicated => Self::UnprocessableEntity(
                format!("Channel title already use, Please choose anther one").to_string(),
            ),
            ChannelErrorRequest::Unknown(cause) => {
                tracing::error!("{:?}", cause);
                ApiError::InternalServerError(cause.to_string())
            }
        }
    }
}

impl From<ParseCreateUserRequestError> for ApiError {
    fn from(value: ParseCreateUserRequestError) -> Self {
        let msg = match &value {
            ParseCreateUserRequestError::EmailAddress(email) => {
                format!("email address {} is invalid", email)
            }
            ParseCreateUserRequestError::FirstName(_) => "First name can't be empty".to_string(),
            ParseCreateUserRequestError::PasswordError(_) => "Entered email is invalid".to_string(),
            ParseCreateUserRequestError::UsernameError(_) => "Username can't be empty".to_string(),
            ParseCreateUserRequestError::PasswordHashingError(_) => {
                "failed to hashing password please try again".to_string()
            }
        };
        match value {
            ParseCreateUserRequestError::PasswordHashingError(_) => Self::InternalServerError(msg),
            _ => Self::UnprocessableEntity(msg),
        }
    }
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

impl From<CreateUserSessionError> for ApiError {
    fn from(value: CreateUserSessionError) -> Self {
        let msg = match &value {
            CreateUserSessionError::Unknown(v) => v.to_string(),
        };
        match value {
            _ => Self::UnprocessableEntity(msg),
        }
    }
}

impl CreateUserRequestBody {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(&self) -> Result<UserCreateRequest, ParseCreateUserRequestError> {
        let first_name = FirstName::new(&self.first_name)?;
        let email = EmailAddress::new(&self.email)?;
        let last_name = LastName::new(self.last_name.as_deref());
        let password = Password::new(&self.password)?;
        let username = Username::new(&self.username)?;
        Ok(UserCreateRequest::new(
            email, password, first_name, last_name, username,
        ))
    }
}
impl LoginUserRequestBody {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(&self) -> Result<GetUserRequest, ParseLoginUserRequestError> {
        let password = Password::new(&self.password)?;
        Ok(GetUserRequest::new(self.email.clone(), password))
    }
}

/// Create a new [User].
///
/// # Responses
///
/// - 201 Created: the [User] was successfully created.
/// - 422 Unprocessable entity: An [User] with the same name already exists.
pub async fn create_user<UB: UserService>(
    State(state): State<AppState<UB>>,
    Json(body): Json<CreateUserRequestBody>,
) -> Result<ApiSuccess<CreateUserResponseData>, ApiError> {
    let domain_req = body.try_into_domain()?;
    state
        .user_service
        .create_user(&domain_req)
        .await
        .map_err(ApiError::from)
        .map(|ref user| {
            // let data = CreateUserRequestBody
            ApiSuccess::new(StatusCode::CREATED, user.into())
        })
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
        .create_session(&SessionCreateRequest::new(
            *user.0.id(),
            Token::new("session_token").unwrap(),
            DateTime::from(Utc::now()),
            DateTime::from(Utc::now()),
        ))
        .await
        .map_err(ApiError::from)?;
    Ok(ApiSuccess::new(
        StatusCode::OK,
        LoginUserResponseData {
            user_info: UserResponseData::from(&user.0),
            session: SessionResponseData::from(&session),
            access_token: user.1.to_string(),
        },
    ))
}
