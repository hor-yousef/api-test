use axum::{Error, Json, extract::State, http::StatusCode, response::IntoResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::user::{
            Channel, ChannelErrorRequest, ChannelTitle, ChannelTitleError, CreateChannelRequest,
            CreateUserError, CreateUserSessionError, EmailAddress, EmailAddressError, FirstName,
            FirstNameError, GetUserError, GetUserRequest, GetUsersError, LastName, Password,
            PasswordError, PasswordHashingError, Session, SessionCreateRequest, Token, User,
            UserCreateRequest, Username, UsernameError, ViewUserDate,
        },
        ports::UserService,
    },
    inbound::http::{AppState, response::ApiResponseBody},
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

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CreateUserRequestBody {
    first_name: String,
    last_name: Option<String>,
    email: String,
    password: String,
    username: String,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct CreateUserResponseData {
    id: u64,
    username: String,
    first_name: String,
    last_name: Option<String>,
    email: String,
    password: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct UserResponseData {
    id: u64,
    username: String,
    first_name: String,
    last_name: Option<String>,
    email: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct SessionResponseData {
    id: u64,
    user_id: u64,
    session_token: String,
    created_at: String,
    expires_at: String,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct LoginUserRequestBody {
    email: String,
    password: String,
}
#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CreateChannelRequestBody {
    title: String,
    disabled: bool,
    user_id: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct CreateChannelResponse {
    id: u64,
    title: String,
    disabled: bool,
    user_id: u64,
}
impl From<&Channel> for CreateChannelResponse {
    fn from(value: &Channel) -> Self {
        Self {
            id: value.id(),
            title: value.title().to_string(),
            disabled: value.disabled(),
            user_id: value.user_id(),
        }
    }
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LoginUserResponseData {
    user_info: UserResponseData,
    session: SessionResponseData,
    access_token: String,
}

impl CreateChannelRequestBody {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(&self) -> Result<CreateChannelRequest, ParseCreateChannelRequestError> {
        let title = ChannelTitle::new(self.title.to_string())?;

        Ok(CreateChannelRequest::new(
            title,
            self.disabled,
            self.user_id,
        ))
    }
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

impl From<&ViewUserDate> for UserResponseData {
    fn from(value: &ViewUserDate) -> Self {
        Self {
            first_name: value.first_name().to_string(),
            last_name: Some(value.last_name().to_string()),
            email: value.email().to_string(),
            id: value.id().clone(),
            username: value.username().to_string(),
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

#[derive(Debug, Clone, Error)]
enum ParseCreateChannelRequestError {
    #[error(transparent)]
    ChannelTitle(#[from] ChannelTitleError),
}
impl From<Error> for ApiError {
    fn from(e: Error) -> Self {
        Self::InternalServerError(e.to_string())
    }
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
            ChannelErrorRequest::Unknown(cause) => {
                tracing::error!("{:?}", cause);
                ApiError::InternalServerError(cause.to_string())
            }
        }
    }
}
impl From<GetUsersError> for ApiError {
    fn from(value: GetUsersError) -> Self {
        match value {
            GetUsersError::NotAllowed => {
                Self::UnprocessableEntity(format!("not allow access this resource").to_string())
            }

            GetUsersError::Unknown(cause) => {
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
impl From<ParseCreateChannelRequestError> for ApiError {
    fn from(value: ParseCreateChannelRequestError) -> Self {
        let msg = match &value {
            ParseCreateChannelRequestError::ChannelTitle(title) => {
                format!("channel title {} is invalid", title)
            }
        };
        Self::UnprocessableEntity(msg)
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

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        use ApiError::*;
        match self {
            InternalServerError(err) => {
                tracing::error!("{}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ApiResponseBody::new_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Internal Server Error".to_string(),
                    )),
                )
                    .into_response()
            }
            UnprocessableEntity(msg) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    msg,
                )),
            )
                .into_response(),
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

/// Gel All [User]s.
///
/// # Responses
///
/// - 200: Successfully Getting all [User].
/// - 402 Unauthorized: Not allow access resource
pub async fn get_users<UB: UserService>(
    State(state): State<AppState<UB>>,
) -> Result<ApiSuccess<Vec<UserResponseData>>, ApiError> {
    state
        .user_service
        .get_all_user()
        .await
        .map_err(ApiError::from)
        .map(|ref users| {
            ApiSuccess::new(
                StatusCode::OK,
                users.iter().map(|user| user.into()).collect(),
            )
        })
}

/// Create a new [Channel].
///
/// # Responses
///
/// - 201 Created: the [Channel] was successfully created.
/// - 422 Unprocessable entity: An [Channel] with the same name already exists.
pub async fn create_channel<UB: UserService>(
    State(state): State<AppState<UB>>,
    Json(body): Json<CreateChannelRequestBody>,
) -> Result<ApiSuccess<CreateChannelResponse>, ApiError> {
    let domain_req = body.try_into_domain()?;
    state
        .user_service
        .create_channel(&domain_req)
        .await
        .map_err(ApiError::from)
        .map(|ref channel| ApiSuccess::new(StatusCode::CREATED, channel.into()))
}

#[cfg(test)]
mod tests {
    use std::{
        mem,
        sync::{Arc, Mutex},
    };

    use axum::{Json, http::StatusCode};

    use crate::{
        domain::channels::{
            models::user::{
                AuthenticationTokenError, Channel, ChannelErrorRequest, CreateChannelRequest,
                CreateUserError, CreateUserSessionError, EmailAddress, FirstName, GetUserError,
                GetUserRequest, GetUsersError, LastName, Password, Session, SessionCreateRequest,
                Token, User, UserCreateRequest, Username, ViewUserDate,
            },
            ports::UserService,
        },
        inbound::http::{
            AppState,
            handler::create_user::{
                ApiSuccess, CreateUserRequestBody, CreateUserResponseData, create_user,
            },
        },
    };

    #[derive(Clone)]
    struct MokeUserService {
        create_user_result: Arc<std::sync::Mutex<Result<User, CreateUserError>>>,
    }

    impl UserService for MokeUserService {
        async fn create_user(&self, _: &UserCreateRequest) -> Result<User, CreateUserError> {
            let mut guard = self.create_user_result.lock().unwrap();
            let mut result = Err(CreateUserError::Unknown("substitute error".into()));
            mem::swap(&mut *guard, &mut result);
            result
        }
        async fn get_all_user(&self) -> Result<Vec<ViewUserDate>, GetUsersError> {
            Ok(vec![])
        }
        async fn get_user(
            &self,
            _: &GetUserRequest,
        ) -> Result<(ViewUserDate, Token), GetUserError> {
            todo!()
        }
        async fn create_session(
            &self,
            _: &SessionCreateRequest,
        ) -> Result<Session, CreateUserSessionError> {
            todo!()
        }
        async fn create_channel(
            &self,
            _: &CreateChannelRequest,
        ) -> Result<Channel, ChannelErrorRequest> {
            todo!()
        }
        async fn verify_identity(&self, _: &Token) -> Result<bool, AuthenticationTokenError> {
            todo!()
        }
    }
    #[tokio::test(flavor = "multi_thread")]
    async fn test_create_user_success() {
        let username = Username::new("Yousef").unwrap();
        let first_name = FirstName::new("Yousef").unwrap();
        let email = EmailAddress::new("yousif0180@gmail.com").unwrap();
        let last_name = LastName::new(None);
        let password = Password::new("A123123").unwrap();
        let service = MokeUserService {
            create_user_result: Arc::new(Mutex::new(Ok(User::new(
                &UserCreateRequest::new(
                    email.clone(),
                    password.clone(),
                    first_name.clone(),
                    last_name.clone(),
                    username.clone(),
                ),
                1,
            )))),
        };
        let state = axum::extract::State(AppState {
            user_service: Arc::new(service),
        });
        let body = Json(CreateUserRequestBody {
            email: email.to_string(),
            first_name: first_name.to_string(),
            last_name: None,
            password: password.to_string(),
            username: username.to_string(),
        });
        let expected = ApiSuccess::new(
            StatusCode::CREATED,
            CreateUserResponseData {
                id: 1,
                username: username.to_string(),
                first_name: first_name.to_string(),
                last_name: Some("".to_string()),
                email: email.to_string(),
                password: password.to_string(),
            },
        );
        let actual = create_user(state, body).await;
        assert!(
            actual.is_ok(),
            "expected create_user to succeed, but got {:?}",
            actual
        );

        let actual = actual.unwrap();
        assert_eq!(
            actual, expected,
            "expected ApiSuccess {:?}, but got {:?}",
            expected, actual
        )
    }
}
