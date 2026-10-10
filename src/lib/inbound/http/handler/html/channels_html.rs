use std::fmt;

use askama::Template;
use axum::{
    Form,
    extract::{Path, Query, State},
    http::Uri,
    response::{Html, IntoResponse, Redirect},
};
use axum_session::{Session, SessionAnyPool};
use serde::Deserialize;

use crate::{
    domain::channels::{
        models::{
            base::ErrorType,
            channel::{
                Channel, ChannelErrorRequest, ChannelTitle, ChannelTitleError,
                CreateChannelRequest, UpdateChannelRequest,
            },
        },
        ports::UserService,
    },
    inbound::http::AppState,
};

impl fmt::Display for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.title())
    }
}

#[derive(Template)]
#[template(path = "channels.html")]
struct ChannelsTemplate<'a> {
    page_title: &'a str,
    channels: Vec<Channel>,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    total_pages: u32,
    current_page: u32,
    total_count: u32,
    user_id: i64,
}
#[derive(Deserialize)]
pub struct ChannelsQuery {
    page: Option<u32>,
}
pub async fn channels_html<US: UserService>(
    State(state): State<AppState<US>>,
    Query(para): Query<ChannelsQuery>,
    session: Session<SessionAnyPool>,
) -> Html<String> {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            ChannelsTemplate {
                page_title: "All Channels",
                channels: vec![],
                error: "You must be logged in to view channels.".to_string(),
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
    let channels = state
        .user_service
        .get_all_channel(page.into(), user_id.try_into().unwrap())
        .await;

    if let Err(err) = channels {
        let error = err.to_string();

        return Html(
            ChannelsTemplate {
                page_title: "All Channels",
                channels: vec![],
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
    let (channels, total) = channels.unwrap();
    let html = ChannelsTemplate {
        page_title: "All Channels",
        channels: channels,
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
#[derive(Template)]
#[template(path = "channel_form.html")]
struct ChannelTemplate<'a> {
    page_title: &'a str,
    channel: Channel,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    mode: &'a str,
    user_id: i64,
    api_base_url: &'a str,
}
#[derive(serde::Deserialize)]
pub struct ChannelPath {
    mode: String,
    id: i64,
}
#[derive(Deserialize)]
pub struct ChannelQuery {
    pub msg: Option<String>,
}
pub async fn channel_html<US: UserService>(
    State(state): State<AppState<US>>,
    Path(path): Path<ChannelPath>,
    session: Session<SessionAnyPool>,
    Query(params): Query<ChannelQuery>,
    uri: Uri,
) -> Html<String> {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    let scheme = uri.scheme_str().unwrap_or("http");
    let host = uri.host().unwrap_or("localhost:8080");
    let api_base_url = &format!("{scheme}://{host}/api/v1");
    if user_id == 0 {
        return Html(
            ChannelTemplate {
                page_title: "Channel",
                channel: Channel::default(),
                error: "You must be logged in to view channels.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
                api_base_url: api_base_url,
            }
            .render()
            .unwrap(),
        );
    }
    if path.mode == "create" {
        return Html(
            ChannelTemplate {
                page_title: "Channel",
                channel: Channel::default(),
                error: "".to_string(),
                error_type: None,
                success: params.msg.as_deref().unwrap_or("").to_string(),
                mode: &path.mode,
                user_id: user_id,
                api_base_url: api_base_url,
            }
            .render()
            .unwrap(),
        );
    }
    let channel = state.user_service.get_channel_details(path.id).await;

    if let Err(err) = channel {
        let error = err.to_string();
        if error == ChannelErrorRequest::NotFound.to_string() {
            return Html(
                ChannelTemplate {
                    page_title: "Channel",
                    channel: Channel::default(),
                    error: "Channel not found.".to_string(),
                    error_type: Some(ErrorType::NotFound),
                    success: "".to_string(),
                    mode: &path.mode,
                    user_id: user_id,
                    api_base_url: api_base_url,
                }
                .render()
                .unwrap(),
            );
        }
        return Html(
            ChannelTemplate {
                page_title: "Channel",
                channel: Channel::default(),
                error: error.to_string(),
                error_type: Some(ErrorType::Server),
                success: params.msg.as_deref().unwrap_or("").to_string(),
                mode: &path.mode,
                user_id: user_id,
                api_base_url: api_base_url,
            }
            .render()
            .unwrap(),
        );
    }

    let html = ChannelTemplate {
        page_title: "Channel",
        channel: channel.unwrap(),
        error: "".to_string(),
        error_type: None,
        success: params.msg.as_deref().unwrap_or("").to_string(),
        mode: &path.mode,
        user_id: user_id,
        api_base_url: api_base_url,
    }
    .render()
    .unwrap();

    Html(html)
}

#[derive(Deserialize)]
pub struct ChannelRequestForm {
    title: Option<String>,
    required_auth: Option<bool>,
    disabled: Option<bool>,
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
    fn try_into_update_domain(
        &self,
        user_id: i64,
    ) -> Result<UpdateChannelRequest, ChannelTitleError> {
        let title = self.title.as_deref().unwrap_or("").to_string();
        let title = ChannelTitle::new(title)?;
        Ok(UpdateChannelRequest::new(
            Some(title),
            self.disabled,
            self.required_auth,
            user_id,
        ))
    }
}

pub async fn post_channel_html<US: UserService>(
    State(state): State<AppState<US>>,
    Path(path): Path<ChannelPath>,
    session: Session<SessionAnyPool>,
    uri: Uri,
    Form(form): Form<ChannelRequestForm>,
) -> impl IntoResponse {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    let scheme = uri.scheme_str().unwrap_or("http");
    let host = uri.host().unwrap_or("localhost:8080");
    let api_base_url = &format!("{scheme}://{host}/api/v1");
    if user_id == 0 {
        return Html(
            ChannelTemplate {
                page_title: "Channel",
                channel: Channel::default(),
                error: "You must be logged in to view channels.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
                api_base_url: api_base_url,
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
                    ChannelTemplate {
                        page_title: "Channel",
                        channel: Channel::default(),
                        error: "Channel title is required.".to_string(),
                        error_type: None,
                        success: String::new(),
                        mode: &path.mode,
                        user_id: user_id,
                        api_base_url: api_base_url,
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
                    ChannelTemplate {
                        page_title: "Channel",
                        channel: Channel::default(),
                        error: err.to_string(),
                        error_type: None,
                        success: String::new(),
                        mode: &path.mode,
                        user_id: user_id,
                        api_base_url: api_base_url,
                    }
                    .render()
                    .unwrap(),
                )
                .into_response();
            }
        };

        return Redirect::to(&format!("/channel/{}/view", created_channel.id())).into_response();
    } else if path.mode == "edit" {
        let update_request = form.try_into_update_domain(user_id);
        if let Err(err) = update_request {
            return Html(
                ChannelTemplate {
                    page_title: "Channel",
                    channel: Channel::default(),
                    error: err.to_string(),
                    error_type: None,
                    success: String::new(),
                    mode: &path.mode,
                    user_id: user_id,
                    api_base_url: api_base_url,
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
        let id = state
            .user_service
            .update_channel_by_id(path.id.try_into().unwrap(), update_request.unwrap())
            .await
            .ok();

        if let Some(id) = id {
            return Redirect::to(&format!("/channel/{}/view", id.id())).into_response();
        }
        return Html(
            ChannelTemplate {
                page_title: "Channel",
                channel: Channel::default(),
                error: "Failed to update channel.".to_string(),
                error_type: None,
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
                api_base_url: api_base_url,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    } else if path.mode == "delete" {
        let result = state
            .user_service
            .delete_channel_by_id(path.id.try_into().unwrap(), user_id)
            .await;
        if let Err(err) = result {
            let error = err.to_string();
            return Html(
                ChannelTemplate {
                    page_title: "Channel",
                    channel: Channel::default(),
                    error: error,
                    error_type: None,
                    success: "".to_string(),
                    mode: &path.mode,
                    user_id: user_id,
                    api_base_url: api_base_url,
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
        return Redirect::to("/channel?msg=Channel+updated+successfully").into_response();
    }
    let channel = state.user_service.get_channel_details(path.id).await;
    if let Err(err) = channel {
        let error = err.to_string();
        if error == ChannelErrorRequest::NotFound.to_string() {
            return Html(
                ChannelTemplate {
                    page_title: "Channel",
                    channel: Channel::default(),
                    error: "Channel not found.".to_string(),
                    error_type: Some(ErrorType::NotFound),
                    success: "".to_string(),
                    mode: &path.mode,
                    user_id: user_id,
                    api_base_url: api_base_url,
                }
                .render()
                .unwrap(),
            )
            .into_response();
        }
        return Html(
            ChannelTemplate {
                page_title: "Channel",
                channel: Channel::default(),
                error: error.to_string(),
                error_type: Some(ErrorType::Server),
                success: "".to_string(),
                mode: &path.mode,
                user_id: user_id,
                api_base_url: api_base_url,
            }
            .render()
            .unwrap(),
        )
        .into_response();
    }

    let html = ChannelTemplate {
        page_title: "Channel",
        channel: channel.unwrap(),
        error: "".to_string(),
        error_type: None,
        success: "".to_string(),
        mode: &path.mode,
        user_id: user_id,
        api_base_url: api_base_url,
    }
    .render()
    .unwrap();

    Html(html).into_response()
}
