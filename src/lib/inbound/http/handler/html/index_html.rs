use askama::Template;
use axum::{extract::State, response::Html};
use axum_session::{Session, SessionAnyPool};

use crate::{domain::channels::ports::UserService, inbound::http::AppState};

#[derive(Template)]
#[template(path = "index.html")]
struct LoginTemplate<'a> {
    page_title: &'a str,
    user_id: i64,
}

pub async fn index_html<US: UserService>(
    State(_): State<AppState<US>>,
    session: Session<SessionAnyPool>,
) -> Html<String> {
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    let html = LoginTemplate {
        page_title: "Home",
        user_id: user_id,
    }
    .render()
    .unwrap();
    Html(html)
}
