use aide::transform::TransformOperation;
use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    domain::channels::{
        models::user::{GetUsersError, ViewUserDate},
        ports::UserService,
    },
    inbound::http::{
        AppState,
        response::{ApiError, ApiErrorData, ApiResponseBody, ApiSuccess},
    },
};
#[derive(Deserialize, JsonSchema)]
pub struct GetUserParams {
    pub page: Option<i64>,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct UserResponseData {
    id: i64,
    username: String,
    first_name: String,
    last_name: Option<String>,
    email: String,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct UserResponse {
    data: Vec<UserResponseData>,
    page: i64,
    total: i64,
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
pub async fn get_users<UB>(
    State(state): State<AppState<UB>>,
    Query(params): Query<GetUserParams>,
) -> Result<ApiSuccess<UserResponse>, ApiError>
where
    UB: UserService,
{
    let page = params.page.unwrap_or_else(|| 0);
    state
        .user_service
        .get_all_user(page)
        .await
        .map_err(ApiError::from)
        .map(|ref users| {
            ApiSuccess::new(
                StatusCode::OK,
                UserResponse {
                    data: users.0.iter().map(|user| user.into()).collect(),
                    page: page,
                    total: users.1,
                },
            )
        })
}

pub fn get_users_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Get all users.")
        .security_requirement("Bearer")
        .response::<200, Json<UserResponse>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
}
