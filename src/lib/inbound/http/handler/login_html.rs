use askama::Template;
use axum::{extract::State, response::Html};
// use axum_session::Session;
// use axum_session_redispool::SessionRedisPool;

use crate::{domain::channels::ports::UserService, inbound::http::AppState};

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate<'a> {
    page_title: &'a str,
    error: &'a str,
}

pub async fn login_html<US: UserService>(
    State(state): State<AppState<US>>,
    // session: Session<SessionRedisPool>,
) -> Html<String> {
    let channels = state.user_service.get_all_channel(0).await;
    if channels.is_err() {
        let error = channels.err().unwrap().to_string();
        return Html(
            LoginTemplate {
                page_title: "User login",
                error: &error,
            }
            .render()
            .unwrap(),
        );
    }
    let html = LoginTemplate {
        page_title: "User login",
        error: "",
    }
    .render()
    .unwrap();
    Html(html)
}
