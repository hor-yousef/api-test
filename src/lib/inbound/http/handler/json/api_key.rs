use std::str::FromStr;

use aide::transform::TransformOperation;
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::{
    domain::channels::{
        models::user::{APIKey, APIKeyError, APIKeyTitle, APIKeyTitleError, CreateAPIKeyRequest},
        ports::UserService,
    },
    inbound::http::{
        AppState, AuthUser,
        response::{ApiError, ApiErrorData, ApiResponseBody, ApiSuccess, AppJson},
    },
};
use thiserror;
#[derive(Debug, Deserialize, Clone, PartialEq, Eq, JsonSchema)]
pub struct APIKeyRequestBody {
    #[schemars(example = "My API Key")]
    pub title: String,
    #[schemars(example = false)]
    pub disabled: bool,
    #[schemars(example = "2028-01-01T00:00:00Z")]
    pub expires_at: DateTime<Utc>,
}

impl APIKeyRequestBody {
    fn try_into_domain(
        &self,
        user_id: i64,
    ) -> Result<CreateAPIKeyRequest, ParseCreateAPIKeyRequestError> {
        let api_key_title = APIKeyTitle::new(&self.title)?;
        Ok(CreateAPIKeyRequest {
            title: api_key_title,
            user_id: user_id,
            disabled: self.disabled,
            expires_at: self.expires_at,
            created_at: Utc::now(),
        })
    }
}
#[derive(Debug, Serialize, Clone, PartialEq, Eq, JsonSchema)]
pub struct APIResponse {
    #[schemars(example = "5c03ceb8-c1e5-4bc4-8073-1ff0a2804f96")]
    id: String,
    #[schemars(example = "My API Key")]
    title: String,
    #[schemars(example = 1)]
    user_id: i64,
    #[schemars(example = false)]
    disabled: bool,
    #[schemars(example = "2028-01-01T00:00:00Z")]
    expires_at: DateTime<Utc>,
    #[schemars(example = "2026-01-01T00:00:00Z")]
    created_at: DateTime<Utc>,
}
#[derive(Debug, Serialize, Clone, PartialEq, Eq, JsonSchema)]
pub struct APIResponseVec {
    #[schemars(example = 1)]
    page: i64,
    #[schemars(example = 10)]
    total: i64,
    data: Vec<APIResponse>,
}

impl From<&APIKey> for APIResponse {
    fn from(value: &APIKey) -> Self {
        APIResponse {
            id: (*value.id()).clone().to_string(),
            title: value.title().to_string(),
            user_id: *value.user_id(),
            disabled: *value.disabled(),
            expires_at: *value.expires_at(),
            created_at: *value.created_at(),
        }
    }
}

impl From<APIKeyError> for ApiError {
    fn from(value: APIKeyError) -> Self {
        match &value {
            APIKeyError::ExpiredAPIKey => {
                Self::UnprocessableEntity("api key already expired".to_string())
            }
            APIKeyError::InvalidAPIKey => Self::UnprocessableEntity("Invalid API Key".to_string()),
            APIKeyError::Unknown(val) => Self::InternalServerError(val.to_string()),
            APIKeyError::NotFound => Self::NotFound("API Key is not found".to_string()),
        }
    }
}
#[derive(Debug, Clone, Error)]
enum ParseCreateAPIKeyRequestError {
    #[error(transparent)]
    APIKeyTitle(#[from] APIKeyTitleError),
}

impl From<ParseCreateAPIKeyRequestError> for ApiError {
    fn from(value: ParseCreateAPIKeyRequestError) -> Self {
        match &value {
            ParseCreateAPIKeyRequestError::APIKeyTitle(_) => {
                Self::UnprocessableEntity("API Key title is not valid".to_string())
            }
        }
    }
}

pub async fn create_api_key<UB: UserService>(
    State(state): State<AppState<UB>>,
    Extension(auth_uer): Extension<AuthUser>,
    AppJson(body): AppJson<APIKeyRequestBody>,
) -> Result<ApiSuccess<APIResponse>, ApiError> {
    let req = body.try_into_domain(auth_uer.user_id)?;
    state
        .user_service
        .create_api_key(&req)
        .await
        .map_err(ApiError::from)
        .map(|val| ApiSuccess::new(StatusCode::CREATED, (&val).into()))
}
pub fn create_api_key_doc<US>(op: TransformOperation) -> TransformOperation
where
    US: UserService,
{
    op.description("Create a new API Key")
        .security_requirement("Bearer")
        .response::<200, Json<ApiResponseBody<APIResponse>>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("API Key Title should pass")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "API Key title can't be empty".to_string(),
                ))
        })
}

#[derive(JsonSchema, Deserialize)]
pub struct GetAPIKeysParam {
    #[schemars(example = 1)]
    pub page: Option<u32>,
}
pub async fn get_api_keys<UB: UserService>(
    State(state): State<AppState<UB>>,
    Extension(auth_uer): Extension<AuthUser>,
    Query(param): Query<GetAPIKeysParam>,
) -> Result<ApiSuccess<APIResponseVec>, ApiError> {
    let req = param.page.unwrap_or(1);
    state
        .user_service
        .get_all_api_keys(req, auth_uer.user_id)
        .await
        .map_err(ApiError::from)
        .map(|val| {
            ApiSuccess::new(
                StatusCode::OK,
                APIResponseVec {
                    page: req.into(),
                    total: val.1,
                    data: val.0.iter().map(Into::into).collect(),
                },
            )
        })
}
pub fn get_api_keys_doc<US>(op: TransformOperation) -> TransformOperation
where
    US: UserService,
{
    op.description("Create a new API Key")
        .security_requirement("Bearer")
        .response::<200, Json<ApiResponseBody<APIResponseVec>>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("API Key Title should pass")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "API Key title can't be empty".to_string(),
                ))
        })
}
#[derive(JsonSchema, Deserialize)]
pub struct GetAPIKeyPath {
    #[schemars(example = "5c03ceb8-c1e5-4bc4-8073-1ff0a2804f96")]
    id: String,
}
pub async fn get_api_key<UB: UserService>(
    State(state): State<AppState<UB>>,
    Extension(auth_uer): Extension<AuthUser>,
    Path(param): Path<GetAPIKeyPath>,
) -> Result<ApiSuccess<APIResponse>, ApiError> {
    let req =
        Uuid::from_str(&param.id).map_err(|err| ApiError::UnprocessableEntity(err.to_string()))?;
    state
        .user_service
        .get_user_api_key_details(req.to_string(), auth_uer.user_id.into())
        .await
        .map_err(ApiError::from)
        .map(|e| ApiSuccess::new(StatusCode::OK, (&e).into()))
}
pub fn get_api_key_doc<US>(op: TransformOperation) -> TransformOperation
where
    US: UserService,
{
    op.description("Create a new API Key")
        .security_requirement("Bearer")
        .response::<200, Json<ApiResponseBody<APIResponse>>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
        .response_with::<404, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("API Key not found")
                .example(ApiResponseBody::new_error(
                    StatusCode::NOT_FOUND,
                    "API Key not found".to_string(),
                ))
        })
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("API Key Title should pass")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "API Key title can't be empty".to_string(),
                ))
        })
}
