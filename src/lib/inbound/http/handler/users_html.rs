use askama::Template;

use crate::domain::channels::models::{base::ErrorType, user::ViewUserDate};

#[derive(Template)]
#[template(path = "users.html")]
struct UsersTemplate<'a> {
    page_title: &'a str,
    users: Vec<ViewUserDate>,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    total_pages: u32,
    current_page: u32,
    total_count: u32,
}

#[derive(Template)]
#[template(path = "user_form.html")]
struct UserFormTemplate<'a> {
    page_title: &'a str,
    user: ViewUserDate,
    error: String,
    error_type: Option<ErrorType>,
    success: String,
    mode: &'a str,
}
