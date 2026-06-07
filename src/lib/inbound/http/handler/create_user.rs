use axum::{Error, Form, Json, http::StatusCode, response::IntoResponse};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::models::user::{
        self, CreateUserError, EmailAddressError, FirstNameError, PasswordError,
        PasswordHashingError, User,
    },
    inbound::http::handler::create_user::ParseCreateUserRequestError::FirstName,
};

#[derive(Clone, Debug)]
pub struct ApiSuccess<T: Serialize + PartialEq>(StatusCode, Json<ApiResponseBody<T>>);

impl<T> PartialEq for ApiSuccess<T>
where
    T: Serialize + PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 && self.1.0 == other.1.0
    }
}

impl<T: Serialize + PartialEq> ApiSuccess<T> {
    fn new(status: StatusCode, data: T) -> Self {
        ApiSuccess(status, Json(ApiResponseBody::new(status, data)))
    }
}

/// Generic response structure shared by all API responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApiResponseBody<T: Serialize + PartialEq> {
    status_code: u16,
    data: T,
}

impl<T: Serialize + PartialEq> ApiResponseBody<T> {
    pub fn new(status_code: StatusCode, data: T) -> Self {
        Self {
            status_code: status_code.as_u16(),
            data,
        }
    }
}

impl<T: Serialize + PartialEq> IntoResponse for ApiSuccess<T> {
    fn into_response(self) -> axum::response::Response {
        (self.0, self.1).into_response()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiError {
    InternalServerError(String),
    UnprocessableEntity(String),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApiErrorData {
    pub message: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CreateUserRequestBody {
    id: String,
    first_name: String,
    last_name: Option<String>,
    email: String,
    password: String,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct CreateUserResponseData {
    first_name: String,
    last_name: Option<String>,
    email: String,
}

// impl From<&User> for CreateUserResponseData {
//     fn from(value: &User) -> Self {
//         Self {
//             first_name: value.first_name().to_string(),
//             last_name: (),
//             email: (),
//         }
//     }
// }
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
}
impl From<Error> for ApiError {
    fn from(e: Error) -> Self {
        Self::InternalServerError(e.to_string())
    }
}
impl From<CreateUserError> for ApiError {
    fn from(value: CreateUserError) -> Self {
        match value {
            CreateUserError::Duplicated { email } => Self::UnprocessableEntity(
                format!("this mail already register {}", email).to_string(),
            ),
            CreateUserError::Unknown(cause) => {
                tracing::error!("{:?}", cause);
                ApiError::InternalServerError(cause.to_string())
            }
        }
    }
}
pub fn create_user() {}
