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

use crate::{
    domain::channels::{
        models::{
            base::AppSessionPool,
            user::{GetUserRequest, Password, PasswordError, SessionCreateRequest, Token},
        },
        ports::UserService,
    },
    inbound::http::AppState,
};

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate<'a> {
    page_title: &'a str,
    login_result: &'a str,
}

pub async fn login_html<US: UserService>(// State(state): State<AppState<US>>,
    // session: Session<SessionRedisPool>,
) -> Html<String> {
    let html = LoginTemplate {
        page_title: "User login",
        login_result: "",
    }
    .render()
    .unwrap();
    Html(html)
}
#[derive(Deserialize)]
pub struct LoginFormRequest {
    email: String,
    password: String,
}

impl LoginFormRequest {
    fn try_into_domain(&self) -> Result<GetUserRequest, PasswordError> {
        let password = Password::new(&self.password)?;
        Ok(GetUserRequest::new(self.email.clone(), password))
    }
}

pub async fn login_html_submit<US: UserService>(
    State(state): State<AppState<US>>,
    session: Session<AppSessionPool>,
    Form(form): Form<LoginFormRequest>,
) -> impl IntoResponse {
    let domain_req = form.try_into_domain();
    if domain_req.is_err() {
        let error = domain_req.err().unwrap().to_string();
        return Html(
            LoginTemplate {
                page_title: "User login",
                login_result: &error,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }
    let user = state.user_service.get_user(&domain_req.unwrap()).await;

    if user.is_err() {
        let error = user.err().unwrap().to_string();
        return Html(
            LoginTemplate {
                page_title: "User login",
                login_result: &error,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }
    let user_data = user.unwrap();
    let user_id = user_data.clone().id().clone();
    let l_session = state
        .user_service
        .get_or_create_session(&SessionCreateRequest::new(
            user_id,
            Token::new("session_token").unwrap(),
            DateTime::from(Utc::now()),
            DateTime::from(Utc::now() + Duration::from_secs(60 * 60 * 24 * 7)),
        ))
        .await;
    if l_session.is_err() {
        let error = l_session.err().unwrap().to_string();
        return Html(
            LoginTemplate {
                page_title: "User login",
                login_result: &error,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }
    session.set("user_id", user_id);
    session.set("session_id", l_session.unwrap().id().clone());
    session.set("username", user_data.username().to_string());
    Redirect::to("/channel").into_response()
}

pub async fn logout_html<US: UserService>(
    State(state): State<AppState<US>>,
    session: Session<AppSessionPool>,
) -> impl IntoResponse {
    let user_id: i32 = session.get("user_id").unwrap_or(0).into();
    let session_id: i32 = session.get("session_id").unwrap_or(0).into();

    let s = state
        .user_service
        .end_user_session(user_id, session_id)
        .await;
    if s.is_ok() {
        session.clear();
    }
    Redirect::to("/").into_response()
}
