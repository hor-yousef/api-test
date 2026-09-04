use askama::Template;
use axum::{extract::State, response::Html};
use axum_session::{Session, SessionAnyPool};

use crate::{domain::channels::ports::UserService, inbound::http::AppState};

#[derive(Template)]
#[template(path = "index.html")]
struct LoginTemplate<'a> {
    page_title: &'a str,
}

pub async fn index_html<US: UserService>(
    State(_): State<AppState<US>>,
    _: Session<SessionAnyPool>,
) -> Html<String> {
    let html = LoginTemplate { page_title: "Home" }.render().unwrap();
    Html(html)
}
