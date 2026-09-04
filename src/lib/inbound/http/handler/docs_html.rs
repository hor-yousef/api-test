use askama::Template;
use axum::{
    extract::State,
    response::{Html, IntoResponse},
};

use crate::{domain::channels::ports::UserService, inbound::http::AppState};

#[derive(Template)]
#[template(path = "docs.html")]
struct DocsTemplate<'a> {
    page_title: &'a str,
}

pub async fn get_docs<US>(State(_): State<AppState<US>>) -> impl IntoResponse
where
    US: UserService,
{
    return Html(
        DocsTemplate {
            page_title: "Docs Template",
        }
        .render()
        .unwrap(),
    )
    .into_response();
}
