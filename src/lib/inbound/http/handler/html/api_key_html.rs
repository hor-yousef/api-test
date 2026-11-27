use std::fmt;

use askama::Template;
use axum::{
    Form,
    extract::{Path, Query, State},
    response::{Html, IntoResponse, Redirect},
};
use axum_session::{Session, SessionAnyPool};
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::Deserialize;

use crate::{
    domain::channels::{
        models::{
            base::ErrorType,
            user::{APIKey, APIKeyError, APIKeyTitle, CreateAPIKeyRequest, UpdateAPIKeyRequest},
        },
        ports::UserService,
    },
    inbound::http::AppState,
};

impl fmt::Display for APIKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.title())
    }
}

#[derive(Template)]
#[template(path = "api_keys.html")]
struct APIKeysTemplate<'a> {
    page_title: &'a str,
    api_keys: Vec<APIKey>,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    total_pages: u32,
    current_page: u32,
    total_count: u32,
    user_id: i64,
}

#[derive(Deserialize)]
pub struct APIKeysQuery {
    page: Option<u32>,
}

pub async fn api_keys_html<US: UserService>(
    State(state): State<AppState<US>>,
    Query(para): Query<APIKeysQuery>,
    session: Session<SessionAnyPool>,
) -> Html<String> {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            APIKeysTemplate {
                page_title: "All API Keys",
                api_keys: vec![],
                error: "You must be logged in to view API Key.".to_string(),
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

    let api_keys = state
        .user_service
        .get_all_api_keys(para.page.unwrap_or(1), user_id.try_into().unwrap())
        .await;

    if let Err(err) = api_keys {
        let error = err.to_string();

        return Html(
            APIKeysTemplate {
                page_title: "All API Keys",
                api_keys: vec![],
                error: error.to_string(),
                error_type: Some(ErrorType::Server),
                success: "".to_string(),
                total_pages: 0,
                current_page: 0,
                total_count: 0,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        );
    }
    let (keys, total) = api_keys.unwrap();
    let html = APIKeysTemplate {
        page_title: "All API Keys",
        api_keys: keys,
        error: "".to_string(),
        error_type: None,
        success: "".to_string(),
        total_count: total.try_into().unwrap(),
        total_pages: ((total + 10 - 1) / 10) as u32,
        current_page: para.page.unwrap_or(1),
        user_id: user_id,
    }
    .render()
    .unwrap();

    Html(html)
}
#[derive(Template)]
#[template(path = "api_key_form.html")]
struct APIKeyTemplate<'a> {
    page_title: &'a str,
    api_key: APIKey,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    mode: &'a str,
    user_id: i64,
}

#[derive(serde::Deserialize)]
pub struct APIKeyPath {
    mode: String,
    id: uuid::Uuid,
}

#[derive(Deserialize)]
pub struct APIKeyQuery {
    pub msg: Option<String>,
}
pub async fn api_key_html<US: UserService>(
    State(state): State<AppState<US>>,
    Path(path): Path<APIKeyPath>,
    session: Session<SessionAnyPool>,
    Query(params): Query<APIKeyQuery>,
) -> Html<String> {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            APIKeyTemplate {
                page_title: "API Key",
                api_key: APIKey::default(),
                error: "You must be logged in to view api key.".to_string(),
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
            APIKeyTemplate {
                page_title: "API Key",
                api_key: APIKey::default(),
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
    let api_key = state
        .user_service
        .get_user_api_key_details(path.id.to_string(), user_id.try_into().unwrap())
        .await;

    if let Err(err) = api_key {
        let error = err.to_string();
        if error == APIKeyError::NotFound.to_string() {
            return Html(
                APIKeyTemplate {
                    page_title: "APIKey",
                    api_key: APIKey::default(),
                    error: "API Key not found.".to_string(),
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
            APIKeyTemplate {
                page_title: "APIKey",
                api_key: APIKey::default(),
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

    let html = APIKeyTemplate {
        page_title: "APIKey",
        api_key: api_key.unwrap(),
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
pub struct APIKeyRequestForm {
    title: Option<String>,
    disabled: Option<bool>,
    expires_at: Option<String>,
}

impl APIKeyRequestForm {
    fn try_into_update_domain(&self) -> Result<UpdateAPIKeyRequest, APIKeyError> {
        let title = self.title.as_deref().unwrap_or("").to_string();
        let title = APIKeyTitle::new(&title).map_err(|err| APIKeyError::Unknown(Box::new(err)))?;
        let exp: Option<DateTime<Utc>> = self
            .expires_at
            .as_deref()
            .map(|date_str| {
                NaiveDateTime::parse_from_str(date_str, "%Y-%m-%dT%H:%M")
                    .map(|dt| dt.and_utc())
                    .map_err(|err| APIKeyError::Unknown(Box::new(err)))
            })
            .transpose()?;
        Ok(UpdateAPIKeyRequest::new(Some(title), self.disabled, exp))
    }
}
pub async fn create_get_api_key_html<US: UserService>(
    session: Session<SessionAnyPool>,
) -> impl IntoResponse {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            APIKeyTemplate {
                page_title: "APIKey",
                api_key: APIKey::default(),
                error: "You must be logged in to view api key.".to_string(),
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

    Html(
        APIKeyTemplate {
            page_title: "APIKey",
            api_key: APIKey::default(),
            error: "".to_string(),
            error_type: None,
            success: "".to_string(),
            mode: "create",
            user_id: user_id,
        }
        .render()
        .unwrap(),
    )
    .into_response()
}

#[derive(Deserialize)]
pub struct CreateAPIKeyRequestForm {
    title: String,
    #[serde(default)]
    disabled: Option<bool>,
    expires_at: String,
}

impl CreateAPIKeyRequestForm {
    fn try_into_domain(&self, user_id: i64) -> Result<CreateAPIKeyRequest, APIKeyError> {
        let title =
            APIKeyTitle::new(&self.title).map_err(|err| APIKeyError::Unknown(Box::new(err)))?;

        let expired = NaiveDateTime::parse_from_str(&self.expires_at, "%Y-%m-%dT%H:%M")
            .map(|dt| dt.and_utc())
            .map_err(|err| APIKeyError::Unknown(Box::new(err)))?;
        Ok(CreateAPIKeyRequest::new(
            user_id,
            title,
            Utc::now(),
            expired.to_utc(),
            self.disabled.unwrap_or_default(),
        ))
    }
}
pub async fn create_post_api_key_html<US: UserService>(
    State(state): State<AppState<US>>,
    session: Session<SessionAnyPool>,
    Form(form): Form<CreateAPIKeyRequestForm>,
) -> impl IntoResponse {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            APIKeyTemplate {
                page_title: "APIKey",
                api_key: APIKey::default(),
                error: "You must be logged in to view api key.".to_string(),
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
    println!("{}", format!("date is: {}", form.expires_at));
    let domain_api = match form.try_into_domain(user_id.try_into().unwrap()) {
        Ok(c) => c,
        Err(err) => {
            return Html(
                APIKeyTemplate {
                    page_title: "APIKey",
                    api_key: APIKey::default(),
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

    let created_api = match state.user_service.create_api_key(&domain_api).await {
        Ok(c) => c,
        Err(err) => {
            return Html(
                APIKeyTemplate {
                    page_title: "APIKey",
                    api_key: APIKey::default(),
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

    return Redirect::to(&format!("/api-key/{}/view", created_api.id())).into_response();
}
pub async fn post_api_key_html<US: UserService>(
    State(state): State<AppState<US>>,
    Path(path): Path<APIKeyPath>,
    session: Session<SessionAnyPool>,
    Form(form): Form<APIKeyRequestForm>,
) -> impl IntoResponse {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            APIKeyTemplate {
                page_title: "APIKey",
                api_key: APIKey::default(),
                error: "You must be logged in to view api key.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    } else if path.mode == "edit" {
        let update_request = form.try_into_update_domain();
        if let Err(err) = update_request {
            return Html(
                APIKeyTemplate {
                    page_title: "APIKey",
                    api_key: APIKey::default(),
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
            .update_api_key_by_id(path.id.to_string(), update_request.unwrap())
            .await
            .ok();
        if let Some(id) = id {
            return Redirect::to(&format!("/api-key/{}/view", id)).into_response();
        }
        return Html(
            APIKeyTemplate {
                page_title: "APIKey",
                api_key: APIKey::default(),
                error: "Failed to update channel.".to_string(),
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
            .get_user_api_key_details(path.id.to_string(), user_id.try_into().unwrap())
            .await;
        if let Err(err) = result {
            let error = err.to_string();
            return Html(
                APIKeyTemplate {
                    page_title: "APIKey",
                    api_key: APIKey::default(),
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
        return Redirect::to("/api-key?msg=Channel+updated+successfully").into_response();
    }
    let api_key = state
        .user_service
        .get_user_api_key_details(path.id.to_string(), user_id.try_into().unwrap())
        .await;
    if let Err(err) = api_key {
        let error = err.to_string();
        if error == APIKeyError::NotFound.to_string() {
            return Html(
                APIKeyTemplate {
                    page_title: "APIKey",
                    api_key: APIKey::default(),
                    error: "API Key not found.".to_string(),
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
            APIKeyTemplate {
                page_title: "APIKey",
                api_key: APIKey::default(),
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

    let html = APIKeyTemplate {
        page_title: "APIKey",
        api_key: api_key.unwrap(),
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
