use std::fmt;

use askama::Template;
use axum::{
    extract::{Path, Query, State},
    response::Html,
};
use axum_session::Session;
use axum_session_redispool::SessionRedisPool;
use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::{
    domain::channels::{
        models::{
            channel::{
                Channel, ChannelErrorRequest, ChannelTitle, ChannelTitleError,
                CreateChannelRequest, UpdateChannelRequest,
            },
            user::{APIKey, APIKeyTitle, UpdateAPIKeyRequest},
        },
        models::user::{APIKey, APIKeyError},
        ports::UserService,
    },
    inbound::http::AppState,
};

impl fmt::Display for APIKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.title())
    }
}

#[derive(PartialEq, Debug, Clone)]
pub enum ErrorType {
    Unauthorized,
    Server,
    NotFound,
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
}

#[derive(Deserialize)]
pub struct APIKeysQuery {
    page: Option<u32>,
}

pub async fn api_keys_html<US: UserService>(
    State(state): State<AppState<US>>,
    Query(para): Query<APIKeysQuery>,
    session: Session<SessionRedisPool>,
) -> Html<String> {
    let user_id: usize = session.get("user_id").unwrap_or(0);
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
    session: Session<SessionRedisPool>,
    Query(params): Query<APIKeyQuery>,
) -> Html<String> {
    let user_id: usize = session.get("user_id").unwrap_or(0);
    if user_id == 0 {
        return Html(
            APIKeyTemplate {
                page_title: "API Key",
                api_key: APIKey::default(),
                error: "You must be logged in to view api key.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                mode: &path.mode,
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
            }
            .render()
            .unwrap(),
        );
    }
    let api_key = state
        .user_service
        .get_user_api_key_details(path.id, user_id.try_into().unwrap())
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
    }
    .render()
    .unwrap();

    Html(html)
}

#[derive(Deserialize)]
pub struct ChannelRequestForm {
    title: Option<String>,
    disabled: Option<bool>,
    expires_at: Option<DateTime<Utc>>,
}

impl ChannelRequestForm {
    fn try_into_domain(&self, user_id: i64) -> Result<CreateChannelRequest, ChannelTitleError> {
        let title = ChannelTitle::new(self.title.as_deref().unwrap_or("").to_string())?;
        Ok(CreateChannelRequest::new(
            title,
            self.disabled.unwrap_or(false),
            user_id,
            self.required_auth.unwrap_or(false),
        ))
    }
    fn try_into_update_domain(&self) -> Result<UpdateAPIKeyRequest, ChannelTitleError> {
        let title = self.title.as_deref().unwrap_or("").to_string();
        let title = APIKeyTitle::new(&title)?;
        Ok(UpdateAPIKeyRequest::new(
            Some(title),
            self.disabled,
            self.expires_at,
        ))
    }
}
// #[derive(Deserialize)]
// pub struct ChannelRequestForm {
//     title: Option<String>,
//     required_auth: Option<bool>,
//     disabled: Option<bool>,
// }

// impl ChannelRequestForm {
//     fn try_into_domain(&self, user_id: i64) -> Result<CreateChannelRequest, ChannelTitleError> {
//         let title = ChannelTitle::new(self.title.as_deref().unwrap_or("").to_string())?;
//         Ok(CreateChannelRequest::new(
//             title,
//             self.disabled.unwrap_or(false),
//             user_id,
//             self.required_auth.unwrap_or(false),
//         ))
//     }
//     fn try_into_update_domain(&self) -> Result<UpdateChannelRequest, ChannelTitleError> {
//         let title = self.title.as_deref().unwrap_or("").to_string();
//         let title = ChannelTitle::new(title)?;
//         Ok(UpdateChannelRequest::new(
//             Some(title),
//             self.disabled,
//             self.required_auth,
//         ))
//     }
// }

pub async fn post_channel_html<US: UserService>(
    State(state): State<AppState<US>>,
    Path(path): Path<APIKeyPath>,
    session: Session<SessionRedisPool>,
    Form(form): Form<ChannelRequestForm>,
) -> impl IntoResponse {
    let user_id: usize = session.get("user_id").unwrap_or(0);
    if user_id == 0 {
        return Html(
            APIKeyTemplate {
                page_title: "APIKey",
                api_key: APIKey::default(),
                error: "You must be logged in to view api key.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                mode: &path.mode,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }

    if path.mode == "create" {
        let domain_channel = match form.try_into_domain(user_id.try_into().unwrap()) {
            Ok(c) => c,
            Err(_) => {
                return Html(
                    APIKeyTemplate {
                        page_title: "APIKey",
                        api_key: APIKey::default(),
                        error: "Channel title is required.".to_string(),
                        error_type: None,
                        success: String::new(),
                        mode: &path.mode,
                    }
                    .render()
                    .unwrap(),
                )
                .into_response();
            }
        };

        let created_channel = match state.user_service.create_channel(&domain_channel).await {
            Ok(c) => c,
            Err(err) => {
                return Html(
                    APIKeyTemplate {
                        page_title: "APIKey",
                        api_key: APIKey::default(),
                        error: err.to_string(),
                        error_type: None,
                        success: String::new(),
                        mode: &path.mode,
                    }
                    .render()
                    .unwrap(),
                )
                .into_response();
            }
        };

        return Redirect::to(&format!("/channel/{}/view", created_channel.id())).into_response();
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
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
        let id = state
            .user_service
            .update_api_key_by_id(path.id, update_request.unwrap())
            .await
            .ok();
        if let Some(id) = id {
            return Redirect::to(&format!("/channel/{}/view", id)).into_response();
        }
        return Html(
            APIKeyTemplate {
                page_title: "APIKey",
                api_key: APIKey::default(),
                error: "Failed to update channel.".to_string(),
                error_type: None,
                success: "".to_string(),
                mode: &path.mode,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    } else if path.mode == "delete" {
        let result = state
            .user_service
            .get_user_api_key_details(path.id, user_id.try_into().unwrap())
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
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
        return Redirect::to("/channel?msg=Channel+updated+successfully").into_response();
    }
    let api_key = state
        .user_service
        .get_user_api_key_details(path.id, user_id.try_into().unwrap())
        .await;
    if let Err(err) = api_key {
        let error = err.to_string();
        if error == ChannelErrorRequest::NotFound.to_string() {
            return Html(
                APIKeyTemplate {
                    page_title: "APIKey",
                    api_key: APIKey::default(),
                    error: "API Key not found.".to_string(),
                    error_type: Some(ErrorType::NotFound),
                    success: "".to_string(),
                    mode: &path.mode,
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
    }
    .render()
    .unwrap();

    Html(html).into_response()
}
