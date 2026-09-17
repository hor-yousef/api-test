use aide::transform::TransformOperation;
use axum::{Json, extract::State, http::StatusCode};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::user::{
            EmailAddress, EmailAddressError, FirstName, FirstNameError, LastName, Password,
            PasswordError, PasswordHashingError, User, UserCreateRequest, UserError,
            UserSessionError, Username, UsernameError,
        },
        ports::UserService,
    },
    inbound::http::{
        AppState,
        response::{ApiError, ApiErrorData, ApiResponseBody, ApiSuccess, AppJson},
    },
};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, JsonSchema)]
pub struct CreateUserRequestBody {
    #[schemars(example = "Yousef".to_string())]
    pub first_name: String,
    #[schemars(example = Some("Ahmed".to_string()))]
    pub last_name: Option<String>,
    #[schemars(example = "yousif0180@gmail.com".to_string())]
    pub email: String,
    #[schemars(example = "Tu89vv66mm".to_string())]
    pub password: String,
    #[schemars(example = "Yousef".to_string())]
    pub username: String,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct CreateUserResponseData {
    #[schemars(example = 101)]
    pub id: i64,
    #[schemars(example = "Yousef".to_string())]
    pub username: String,
    #[schemars(example = "Yousef".to_string())]
    pub first_name: String,
    #[schemars(example = Some("Ahmed".to_string()))]
    pub last_name: Option<String>,
    #[schemars(example = "yousif0180@gmail.com".to_string())]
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

impl From<UserError> for ApiError {
    fn from(value: UserError) -> Self {
        match value {
            UserError::DuplicatedEmail { email } => Self::UnprocessableEntity(
                format!("this mail already register {}", email).to_string(),
            ),
            UserError::DuplicatedUsername { username } => Self::UnprocessableEntity(
                format!("this username already register {}", username).to_string(),
            ),
            UserError::Unknown(cause) => {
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

impl From<UserSessionError> for ApiError {
    fn from(value: UserSessionError) -> Self {
        let msg = match &value {
            UserSessionError::Unknown(v) => v.to_string(),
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
    AppJson(body): AppJson<CreateUserRequestBody>,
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
pub fn create_user_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Create a User.")
        .response::<200, Json<Vec<CreateUserResponseData>>>()
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Email should be unique")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "this mail already register".to_string(),
                ))
        })
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Username should be unique")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "this username already register".to_string(),
                ))
        })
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
                    "(First name - Username - password) can't be empty".to_string(),
                ))
        })
}
