use askama::Template;
use axum::{
    Form,
    extract::{Path, Query, State},
    response::{Html, IntoResponse, Redirect},
};
use axum_session::{Session, SessionAnyPool};
use serde::Deserialize;

use crate::{
    domain::channels::{
        models::{
            base::ErrorType,
            user::{
                EmailAddress, FirstName, GetUserError, LastName, Password, UserCreateRequest,
                UserError, UserUpdateRequest, Username, ViewUserDate,
            },
        },
        ports::UserService,
    },
    inbound::http::AppState,
};

#[derive(Template)]
#[template(path = "users.html")]
struct UsersTemplate<'a> {
    page_title: &'a str,
    users: Vec<ViewUserDate>,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    total_pages: u32,
    current_page: u32,
    total_count: u32,
    user_id: i64,
}

#[derive(Template)]
#[template(path = "user_form.html")]
struct UserFormTemplate<'a> {
    page_title: &'a str,
    user: ViewUserDate,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    mode: &'a str,
    user_id: i64,
}

#[derive(Deserialize)]
pub struct UsersQuery {
    page: Option<u32>,
}
pub async fn users_html<US: UserService>(
    State(state): State<AppState<US>>,
    Query(para): Query<UsersQuery>,
    session: Session<SessionAnyPool>,
) -> Html<String> {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    let username: String = session.get("username").unwrap_or("".to_string());
    if user_id == 0 || username == "" {
        return Html(
            UsersTemplate {
                page_title: "All Users",
                users: vec![],
                error: "You must be logged in to view users.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                total_pages: 0,
                total_count: 0,
                current_page: 0,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        );
    }
    let page = para.page.unwrap_or(1);
    let users = state.user_service.get_all_user(page.into()).await;

    if let Err(err) = users {
        let error = err.to_string();

        return Html(
            UsersTemplate {
                page_title: "All Users",
                users: vec![],
                error: error.to_string(),
                error_type: Some(ErrorType::Server),
                success: "".to_string(),
                total_pages: 0,
                total_count: 0,
                current_page: 0,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        );
    }
    let (users, total) = users.unwrap();
    let html = UsersTemplate {
        page_title: "All Users",
        users,
        error: "".to_string(),
        error_type: None,
        success: "".to_string(),
        total_pages: ((total + 10 - 1) / 10) as u32,
        total_count: total.try_into().unwrap(),
        current_page: page,
        user_id: user_id,
    }
    .render()
    .unwrap();

    Html(html)
}

#[derive(serde::Deserialize)]
pub struct UserFormPath {
    mode: String,
    id: i64,
}
#[derive(Deserialize)]
pub struct UserFormQuery {
    pub msg: Option<String>,
}
pub async fn user_form_html<US: UserService>(
    State(state): State<AppState<US>>,
    Path(path): Path<UserFormPath>,
    session: Session<SessionAnyPool>,
    Query(params): Query<UserFormQuery>,
) -> Html<String> {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            UserFormTemplate {
                page_title: "User",
                user: ViewUserDate::default(),
                error: "You must be logged in to view user.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        );
    }
    if path.mode == "create" {
        return Html(
            UserFormTemplate {
                page_title: "User",
                user: ViewUserDate::default(),
                error: "".to_string(),
                error_type: None,
                success: params.msg.as_deref().unwrap_or("").to_string(),
                mode: &path.mode,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        );
    }
    let user = state.user_service.get_user_details(path.id).await;

    if let Err(err) = user {
        let error = err.to_string();
        if error == GetUserError::NotFound.to_string() {
            return Html(
                UserFormTemplate {
                    page_title: "User",
                    user: ViewUserDate::default(),
                    error: "User not found.".to_string(),
                    error_type: Some(ErrorType::NotFound),
                    success: "".to_string(),
                    mode: &path.mode,
                    user_id: user_id,
                }
                .render()
                .unwrap(),
            );
        }
        return Html(
            UserFormTemplate {
                page_title: "User",
                user: ViewUserDate::default(),
                error: error.to_string(),
                error_type: Some(ErrorType::Server),
                success: params.msg.as_deref().unwrap_or("").to_string(),
                mode: &path.mode,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        );
    }

    let html = UserFormTemplate {
        page_title: "User",
        user: user.unwrap(),
        error: "".to_string(),
        error_type: None,
        success: params.msg.as_deref().unwrap_or("").to_string(),
        mode: &path.mode,
        user_id: user_id,
    }
    .render()
    .unwrap();

    Html(html)
}

#[derive(Deserialize)]
pub struct UserUpdateRequestForm {
    first_name: Option<String>,
    last_name: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct CreateUserRequestForm {
    pub first_name: String,
    pub last_name: Option<String>,
    pub email: String,
    pub password: String,
    pub username: String,
}

impl CreateUserRequestForm {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(&self) -> Result<UserCreateRequest, UserError> {
        let first_name =
            FirstName::new(&self.first_name).map_err(|err| UserError::Unknown(Box::new(err)))?;
        let email =
            EmailAddress::new(&self.email).map_err(|err| UserError::Unknown(Box::new(err)))?;
        let last_name = LastName::new(self.last_name.as_deref());
        let password =
            Password::new(&self.password).map_err(|err| UserError::Unknown(Box::new(err)))?;
        let username =
            Username::new(&self.username).map_err(|err| UserError::Unknown(Box::new(err)))?;
        Ok(UserCreateRequest::new(
            email, password, first_name, last_name, username,
        ))
    }
}
impl UserUpdateRequestForm {
    fn try_into_update_domain(&self) -> Result<UserUpdateRequest, UserError> {
        let first_name = FirstName::new(self.first_name.as_deref().unwrap_or(""))
            .map_err(|err| UserError::Unknown(Box::new(err)))?;
        let last_name = LastName::new(self.last_name.as_deref());
        Ok(UserUpdateRequest::new(first_name, last_name))
    }
}

pub async fn post_create_user_html<US: UserService>(
    State(state): State<AppState<US>>,
    session: Session<SessionAnyPool>,
    Form(form): Form<CreateUserRequestForm>,
) -> impl IntoResponse {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            UserFormTemplate {
                page_title: "User",
                user: ViewUserDate::default(),
                error: "You must be logged in to view user.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                mode: "create",
                user_id: user_id,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }

    let domain_user = match form.try_into_domain() {
        Ok(c) => c,
        Err(err) => {
            return Html(
                UserFormTemplate {
                    page_title: "User",
                    user: ViewUserDate::default(),
                    error: err.to_string(),
                    error_type: None,
                    success: String::new(),
                    mode: "create",
                    user_id: user_id,
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
    };

    let created_user = match state.user_service.create_user(&domain_user).await {
        Ok(c) => c,
        Err(err) => {
            return Html(
                UserFormTemplate {
                    page_title: "User",
                    user: ViewUserDate::default(),
                    error: err.to_string(),
                    error_type: None,
                    success: String::new(),
                    mode: "create",
                    user_id: user_id,
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
    };

    return Redirect::to(&format!("/user/{}/view", created_user.id())).into_response();
}

pub async fn post_user_html<US: UserService>(
    State(state): State<AppState<US>>,
    Path(path): Path<UserFormPath>,
    session: Session<SessionAnyPool>,
    Form(form): Form<UserUpdateRequestForm>,
) -> impl IntoResponse {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            UserFormTemplate {
                page_title: "User",
                user: ViewUserDate::default(),
                error: "You must be logged in to view user.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }

    if path.mode == "edit" {
        let update_request = form.try_into_update_domain();
        if let Err(err) = update_request {
            return Html(
                UserFormTemplate {
                    page_title: "User",
                    user: ViewUserDate::default(),
                    error: err.to_string(),
                    error_type: None,
                    success: String::new(),
                    mode: &path.mode,
                    user_id: user_id,
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
        let id = state
            .user_service
            .update_user_by_id(path.id.try_into().unwrap(), update_request.unwrap())
            .await
            .ok();
        if let Some(id) = id {
            return Redirect::to(&format!("/user/{}/view", id)).into_response();
        }
        return Html(
            UserFormTemplate {
                page_title: "User",
                user: ViewUserDate::default(),
                error: "Failed to update user.".to_string(),
                error_type: None,
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    } else if path.mode == "delete" {
        let result = state
            .user_service
            .delete_user_by_id(path.id.try_into().unwrap())
            .await;
        if let Err(err) = result {
            let error = err.to_string();
            return Html(
                UserFormTemplate {
                    page_title: "User",
                    user: ViewUserDate::default(),
                    error: error,
                    error_type: None,
                    success: "".to_string(),
                    mode: &path.mode,
                    user_id: user_id,
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
        return Redirect::to(
            "/users
            ?msg=User+updated+successfully",
        )
        .into_response();
    }
    let user = state.user_service.get_user_details(path.id).await;
    if let Err(err) = user {
        let error = err.to_string();
        if error == GetUserError::NotFound.to_string() {
            return Html(
                UserFormTemplate {
                    page_title: "User",
                    user: ViewUserDate::default(),
                    error: "User not found.".to_string(),
                    error_type: Some(ErrorType::NotFound),
                    success: "".to_string(),
                    mode: &path.mode,
                    user_id: user_id,
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
        return Html(
            UserFormTemplate {
                page_title: "User",
                user: ViewUserDate::default(),
                error: error.to_string(),
                error_type: Some(ErrorType::Server),
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }

    let html = UserFormTemplate {
        page_title: "User",
        user: user.unwrap(),
        error: "".to_string(),
        error_type: None,
        success: "".to_string(),
        mode: &path.mode,
        user_id: user_id,
    }
    .render()
    .unwrap();

    Html(html).into_response()
}
