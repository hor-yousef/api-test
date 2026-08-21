use aide::transform::TransformOperation;
use axum::{
    Extension, Json,
    extract::{Query, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::user::{GetSessionError, Session, Token, TokenError},
        ports::UserService,
    },
    inbound::http::{
        AppState, AuthUser,
        response::{ApiError, ApiErrorData, ApiResponseBody, ApiSuccess},
    },
};

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub struct RefreshTokenRequest {
    refresh_token: String,
}
impl RefreshTokenRequest {
    pub fn try_into_domain(&self) -> Result<Token, ParseGetSessionError> {
        Token::new(&self.refresh_token).map_err(|err| ParseGetSessionError::TokenError(err))
    }
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct RefreshTokenResponse {
    access_token: String,
}

impl From<&Token> for RefreshTokenResponse {
    fn from(value: &Token) -> Self {
        RefreshTokenResponse {
            access_token: value.to_string(),
        }
    }
}
impl Token {
    pub fn try_into_domain(raw: String) -> Result<Token, TokenError> {
        Token::new(&raw)
    }
}

#[derive(Debug, Error)]
pub enum ParseGetSessionError {
    #[error(transparent)]
    TokenError(#[from] TokenError),
}
impl From<ParseGetSessionError> for ApiError {
    fn from(value: ParseGetSessionError) -> Self {
        match &value {
            ParseGetSessionError::TokenError(err) => ApiError::UnprocessableEntity(err.to_string()),
        }
    }
}
impl From<GetSessionError> for ApiError {
    fn from(value: GetSessionError) -> Self {
        match &value {
            GetSessionError::FailToGenerateToken => ApiError::UnprocessableEntity(
                "Fail to generate token, please try again".to_string(),
            ),
            GetSessionError::InvalidRefreshToken => ApiError::Unauthorized(
                "Invalid refresh token, Login again to get valid token".to_string(),
            ),
            GetSessionError::NotAllowed => {
                ApiError::UnprocessableEntity("not allowed to access this resource".to_string())
            }
            GetSessionError::Unknown(_) => {
                ApiError::InternalServerError("Internal Error".to_string())
            }
        }
    }
}
pub async fn refresh_token<UB: UserService>(
    State(state): State<AppState<UB>>,
    Json(body): Json<RefreshTokenRequest>,
) -> Result<ApiSuccess<RefreshTokenResponse>, ApiError> {
    let req = body.try_into_domain()?;
    match state
        .user_service
        .refresh_token(&req)
        .await
        .map_err(ApiError::from)
    {
        Err(err) => Err(err),
        Ok(data) => Ok(ApiSuccess::new(
            StatusCode::OK,
            RefreshTokenResponse {
                access_token: data.to_string(),
            },
        )),
    }
}

// Get All Session
#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema, Clone)]
pub struct ViewSession {
    #[schemars(example = "1")]
    id: i64,
    #[schemars(example = "1")]
    user_id: i64,
    #[schemars(example = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9...")]
    session_token: String,
    #[schemars(example = "2021-01-01T00:00:00Z")]
    created_at: DateTime<Utc>,
    #[schemars(example = "2021-01-01T00:00:00Z")]
    expires_at: DateTime<Utc>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct SessionsResponse {
    data: Vec<ViewSession>,
    #[schemars(example = "10")]
    total: u32,
    #[schemars(example = "0")]
    page: u32,
}
#[derive(Deserialize, PartialEq, Eq, JsonSchema)]
pub struct GetAllSessionParam {
    page: Option<u32>,
}

impl From<&Session> for ViewSession {
    fn from(value: &Session) -> Self {
        Self {
            id: *value.id(),
            user_id: *value.user_id(),
            session_token: value.session_token().to_string(),
            created_at: *value.created_at(),
            expires_at: *value.expires_at(),
        }
    }
}
pub async fn get_sessions<UB>(
    State(state): State<AppState<UB>>,
    Query(param): Query<GetAllSessionParam>,
    Extension(auth_uer): Extension<AuthUser>,
) -> Result<ApiSuccess<SessionsResponse>, ApiError>
where
    UB: UserService,
{
    let page = param.page.unwrap_or(0);
    state
        .user_service
        .get_all_user_session(page, auth_uer.user_id)
        .await
        .map_err(ApiError::from)
        .map(|ref sessions| {
            ApiSuccess::new(
                StatusCode::OK,
                SessionsResponse {
                    data: sessions.0.iter().map(|session| session.into()).collect(),
                    total: sessions.1,
                    page: page.into(),
                },
            )
        })
}

pub fn get_sessions_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Get all users.")
        .security_requirement("Bearer")
        .response::<200, Json<SessionsResponse>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
}
