use axum::{Extension, extract::State, http::StatusCode};
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::user::{APIKey, APIKeyError, APIKeyTitle, APIKeyTitleError, CreateAPIKeyRequest},
        ports::UserService,
    },
    inbound::http::{
        AppState, AuthUser,
        response::{ApiError, ApiSuccess, AppJson},
    },
};
use thiserror;
#[derive(Debug, Deserialize, Clone, PartialEq, Eq, JsonSchema)]
pub struct CreateAPIKeyRequestBody {
    title: String,
    disabled: bool,
    expires_at: DateTime<Utc>,
}

impl CreateAPIKeyRequestBody {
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
pub struct CreateAPIResponse {
    id: String,
    title: String,
    user_id: i64,
    disabled: bool,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl From<APIKey> for CreateAPIResponse {
    fn from(value: APIKey) -> Self {
        CreateAPIResponse {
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
    AppJson(body): AppJson<CreateAPIKeyRequestBody>,
) -> Result<ApiSuccess<CreateAPIResponse>, ApiError> {
    let req = body.try_into_domain(auth_uer.user_id)?;
    state
        .user_service
        .create_api_key(&req)
        .await
        .map_err(ApiError::from)
        .map(|val| ApiSuccess::new(StatusCode::CREATED, val.into()))
}
