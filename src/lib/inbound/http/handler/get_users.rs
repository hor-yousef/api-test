use axum::{extract::State, http::StatusCode};
use serde::Serialize;

use crate::{
    domain::channels::{
        models::user::{GetUsersError, ViewUserDate},
        ports::UserService,
    },
    inbound::http::{
        AppState,
        response::{ApiError, ApiSuccess},
    },
};

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct UserResponseData {
    id: i64,
    username: String,
    first_name: String,
    last_name: Option<String>,
    email: String,
}

impl From<&ViewUserDate> for UserResponseData {
    fn from(value: &ViewUserDate) -> Self {
        Self {
            first_name: value.first_name().to_string(),
            last_name: Some(value.last_name().to_string()),
            email: value.email().to_string(),
            id: value.id().clone(),
            username: value.username().to_string(),
        }
    }
}
impl From<GetUsersError> for ApiError {
    fn from(value: GetUsersError) -> Self {
        match value {
            GetUsersError::NotAllowed => {
                Self::UnprocessableEntity(format!("not allow access this resource").to_string())
            }

            GetUsersError::Unknown(cause) => {
                tracing::error!("{:?}", cause);
                ApiError::InternalServerError(cause.to_string())
            }
        }
    }
}

/// Gel All [User]s.
///
/// # Responses
///
/// - 200: Successfully Getting all [User].
/// - 402 Unauthorized: Not allow access resource
pub async fn get_users<UB: UserService>(
    State(state): State<AppState<UB>>,
) -> Result<ApiSuccess<Vec<UserResponseData>>, ApiError> {
    state
        .user_service
        .get_all_user()
        .await
        .map_err(ApiError::from)
        .map(|ref users| {
            ApiSuccess::new(
                StatusCode::OK,
                users.iter().map(|user| user.into()).collect(),
            )
        })
}
