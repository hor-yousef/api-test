use axum::{Json, extract::State, http::StatusCode};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::channel::ChannelErrorRequest,
        models::user::{
            CreateUserError, CreateUserSessionError, EmailAddress, EmailAddressError, FirstName,
            FirstNameError, LastName, Password, PasswordError, PasswordHashingError, User,
            UserCreateRequest, Username, UsernameError,
        },
        ports::UserService,
    },
    inbound::http::{
        AppState,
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
#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct CreateUserResponseData {
    pub id: i64,
    pub username: String,
    pub first_name: String,
    pub last_name: Option<String>,
    pub email: String,
    pub password: String,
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
