use askama::Template;
use axum::{
    extract::State,
    response::{Html, IntoResponse},
};
use axum_session::{Session, SessionAnyPool};

use crate::{domain::channels::ports::UserService, inbound::http::AppState};

#[derive(Template)]
#[template(path = "docs.html")]
struct DocsTemplate<'a> {
    page_title: &'a str,
    user_id: i64,
}

pub async fn get_docs<US>(
    State(_): State<AppState<US>>,
    session: Session<SessionAnyPool>,
) -> impl IntoResponse
where
    US: UserService,
{
    let user_id: i64 = session.get("user_id").unwrap_or(0).into();
    return Html(
        DocsTemplate {
            page_title: "Docs Template",
            user_id: user_id,
        }
        .render()
        .unwrap(),
    )
    .into_response();
}
