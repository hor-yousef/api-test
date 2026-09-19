use std::time::Duration;

use askama::Template;
use axum::{
    Form,
    extract::State,
    response::{Html, IntoResponse, Redirect},
};
use axum_session::Session;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use thiserror::Error;

use crate::{
    domain::channels::{
        models::{
            base::AppSessionPool,
            user::{
                EmailAddress, EmailAddressError, FirstName, FirstNameError, LastName, Password,
                PasswordError, PasswordHashingError, SessionCreateRequest, Token,
                UserCreateRequest, UserError, Username, UsernameError,
            },
        },
        ports::UserService,
    },
    inbound::http::AppState,
};

#[derive(Template)]
#[template(path = "register.html")]
pub struct RegisterTemplate {
    pub page_title: &'static str,
    pub register_result: String,
}
pub async fn register_user<US>(_: Session<AppSessionPool>) -> impl IntoResponse
where
    US: UserService,
{
    Html(
        RegisterTemplate {
            page_title: "Register",
            register_result: "".to_string(),
        }
        .render()
        .unwrap(),
    )
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct RegisterForm {
    pub first_name: String,
    pub last_name: Option<String>,
    pub username: String,
    pub email: String,
    pub password: String,
    pub confirm_password: String,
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
    #[error("Passwords do not match")]
    PasswordMismatch,
}

impl From<ParseCreateUserRequestError> for RegisterTemplate {
    fn from(err: ParseCreateUserRequestError) -> Self {
        let error_message = match err {
            ParseCreateUserRequestError::EmailAddress(e) => format!("Invalid email: {e}"),
            ParseCreateUserRequestError::FirstName(e) => format!("Invalid first name: {e}"),
            ParseCreateUserRequestError::UsernameError(e) => format!("Invalid username: {e}"),
            ParseCreateUserRequestError::PasswordError(e) => format!("Invalid password: {e}"),
            ParseCreateUserRequestError::PasswordHashingError(e) => {
                tracing::error!("Password hashing failed: {:?}", e);
                "An unexpected error occurred while processing your password.".to_string()
            }
            ParseCreateUserRequestError::PasswordMismatch => "Passwords do not match.".to_string(),
        };

        RegisterTemplate {
            page_title: "Register",
            register_result: error_message,
        }
    }
}
impl From<UserError> for RegisterTemplate {
    fn from(value: UserError) -> Self {
        match value {
            UserError::DuplicatedEmail { email } => RegisterTemplate {
                page_title: "Register",
                register_result: format!("this mail already register {email}"),
            },
            UserError::DuplicatedUsername { username } => RegisterTemplate {
                page_title: "Register",
                register_result: format!("this username already register {username}"),
            },
            UserError::Unknown(cause) => {
                tracing::error!("{:?}", cause);
                RegisterTemplate {
                    page_title: "Register",
                    register_result: "Internal Server error, contact with us".to_string(),
                }
            }
        }
    }
}
impl RegisterForm {
    fn try_into_domain(self) -> Result<UserCreateRequest, ParseCreateUserRequestError> {
        if self.password != self.confirm_password {
            return Err(ParseCreateUserRequestError::PasswordMismatch);
        }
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

pub async fn post_register_user<US>(
    State(state): State<AppState<US>>,
    session: Session<AppSessionPool>,
    Form(form): Form<RegisterForm>,
) -> impl IntoResponse
where
    US: UserService,
{
    let request = form.try_into_domain();
    if request.is_err() {
        let err: RegisterTemplate = request.err().unwrap().into();
        return Html(err.render().unwrap()).into_response();
    }
    let result = state.user_service.create_user(&request.unwrap()).await;
    if result.is_err() {
        let err: RegisterTemplate = result.err().unwrap().into();
        return Html(err.render().unwrap()).into_response();
    }
    let user = result.unwrap();
    let l_session = state
        .user_service
        .get_or_create_session(&SessionCreateRequest::new(
            user.id(),
            Token::new("session_token").unwrap(),
            DateTime::from(Utc::now()),
            DateTime::from(Utc::now() + Duration::from_secs(60 * 60 * 24 * 7)),
        ))
        .await;
    if l_session.is_err() {
        let error = l_session.err().unwrap().to_string();
        return Html(
            RegisterTemplate {
                page_title: "Register",
                register_result: error.to_string(),
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }
    session.set("user_id", user.id());
    session.set("session_id", *l_session.unwrap().id());
    session.set("username", user.username().to_string());
    Redirect::to("/channel").into_response()
}
