use askama::Template;
use axum::{extract::State, response::Html};
use axum_session::Session;
use axum_session_redispool::SessionRedisPool;

use crate::{
    domain::channels::{models::channel::Channel, ports::UserService},
    inbound::http::AppState,
};

use std::fmt;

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
    error: &'a str,
}

pub async fn channels_html<US: UserService>(
    State(state): State<AppState<US>>,
    session: Session<SessionRedisPool>,
) -> Html<String> {
    let user_id: usize = session.get("user_id").unwrap_or(0);
    if user_id == 0 {
        return Html(
            ChannelsTemplate {
                page_title: "All Channels",
                channels: vec![],
                error: "You must be logged in to view channels.",
            }
            .render()
            .unwrap(),
        );
    }
    let channels = state.user_service.get_all_channel(0).await;
    if channels.is_err() {
        let error = channels.err().unwrap().to_string();
        return Html(
            ChannelsTemplate {
                page_title: "All Channels",
                channels: vec![],
                error: &error,
            }
            .render()
            .unwrap(),
        );
    }
    let html = ChannelsTemplate {
        page_title: "All Channels",
        channels: channels.unwrap().0,
        error: "",
    }
    .render()
    .unwrap();
    Html(html)
}
