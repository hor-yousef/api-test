use askama::Template;
use axum::{
    extract::{Query, State},
    response::Html,
};
use axum_session::Session;
use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::{
    domain::channels::{
        models::{
            base::{AppSessionPool, ErrorType},
            user::Session as LocalSession,
        },
        ports::UserService,
    },
    inbound::http::AppState,
};

#[derive(Template)]
#[template(path = "sessions.html")]
struct SessionsTemplate<'a> {
    page_title: &'a str,
    sessions: Vec<LocalSession>,
    now: &'a DateTime<Utc>,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    total_pages: u32,
    current_page: u32,
    total_count: u32,
    user_id: i64,
}
#[derive(Deserialize)]
pub struct SessionsQuery {
    page: Option<u32>,
}
pub async fn sessions_html<US: UserService>(
    State(state): State<AppState<US>>,
    Query(para): Query<SessionsQuery>,
    session: Session<AppSessionPool>,
) -> Html<String> {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    if user_id == 0 {
        return Html(
            SessionsTemplate {
                page_title: "All Channels",
                sessions: vec![],
                error: "You must be logged in to view channels.".to_string(),
                error_type: Some(ErrorType::Unauthorized),
                success: "".to_string(),
                total_pages: 0,
                total_count: 0,
                current_page: 0,
                now: &Utc::now(),
                user_id: user_id,
            }
            .render()
            .unwrap(),
        );
    }
    let page = para.page.unwrap_or(1);
    let result = state
        .user_service
        .get_all_user_session(page.into(), user_id.try_into().unwrap())
        .await;

    if let Err(err) = result {
        let error = err.to_string();

        return Html(
            SessionsTemplate {
                page_title: "All Channels",
                sessions: vec![],
                error: error.to_string(),
                error_type: Some(ErrorType::Server),
                success: "".to_string(),
                total_pages: 0,
                total_count: 0,
                current_page: 0,
                now: &Utc::now(),
                user_id: user_id,
            }
            .render()
            .unwrap(),
        );
    }
    let (sessions, total) = result.unwrap();
    let html = SessionsTemplate {
        page_title: "All Channels",
        sessions,
        error: "".to_string(),
        error_type: None,
        success: "".to_string(),
        total_pages: ((total + 10 - 1) / 10) as u32,
        total_count: total.try_into().unwrap(),
        current_page: page,
        now: &Utc::now(),
        user_id: user_id,
    }
    .render()
    .unwrap();

    Html(html)
}
