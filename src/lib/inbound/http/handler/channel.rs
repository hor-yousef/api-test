use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::channel::{Channel, ChannelTitle, ChannelTitleError, CreateChannelRequest},
        ports::UserService,
    },
    inbound::http::{
        AppState,
        response::{ApiError, ApiSuccess},
    },
};
#[derive(Debug, Clone, Error)]
enum ParseCreateChannelRequestError {
    #[error(transparent)]
    ChannelTitle(#[from] ChannelTitleError),
}

#[derive(Deserialize)]
pub struct ChannelParams {
    page: Option<i64>,
}
impl From<ParseCreateChannelRequestError> for ApiError {
    fn from(value: ParseCreateChannelRequestError) -> Self {
        let msg = match &value {
            ParseCreateChannelRequestError::ChannelTitle(title) => {
                format!("channel title {} is invalid", title)
            }
        };
        Self::UnprocessableEntity(msg)
    }
}
#[derive(Serialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct CreateChannelResponse {
    id: i64,
    title: String,
    disabled: bool,
    user_id: i64,
}
#[derive(Serialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct ChannelsResponse {
    data: Vec<CreateChannelResponse>,
    total: i64,
    page: i64,
}

impl From<&Channel> for CreateChannelResponse {
    fn from(value: &Channel) -> Self {
        Self {
            id: value.id(),
            title: value.title().to_string(),
            disabled: value.disabled(),
            user_id: value.user_id(),
        }
    }
}
#[derive(Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct CreateChannelRequestBody {
    title: String,
    disabled: bool,
    user_id: i64,
    required_auth: Option<bool>,
}

impl CreateChannelRequestBody {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(&self) -> Result<CreateChannelRequest, ParseCreateChannelRequestError> {
        let title = ChannelTitle::new(self.title.to_string())?;

        Ok(CreateChannelRequest::new(
            title,
            self.disabled,
            self.user_id,
            self.required_auth.unwrap_or_default(),
        ))
    }
}
/// Create a new [Channel].
///
/// # Responses
///
/// - 201 Created: the [Channel] was successfully created.
/// - 422 Unprocessable entity: An [Channel] with the same name already exists.
pub async fn create_channel<UB: UserService>(
    State(state): State<AppState<UB>>,
    Json(body): Json<CreateChannelRequestBody>,
) -> Result<ApiSuccess<CreateChannelResponse>, ApiError> {
    let domain_req = body.try_into_domain()?;
    state
        .user_service
        .create_channel(&domain_req)
        .await
        .map_err(ApiError::from)
        .map(|ref channel| ApiSuccess::new(StatusCode::CREATED, channel.into()))
}

/// Gel all [Channel].
///
/// # Responses
///
/// - 200 Success: the [Channel] was successfully get.
/// - 422 Unprocessable entity: An [Channel]
pub async fn get_channels<UB: UserService>(
    State(state): State<AppState<UB>>,
    Query(params): Query<ChannelParams>,
) -> Result<ApiSuccess<ChannelsResponse>, ApiError> {
    let page = params.page.unwrap_or_else(|| 0);
    state
        .user_service
        .get_all_channel(page)
        .await
        .map_err(ApiError::from)
        .map(|ref channels| {
            ApiSuccess::new(
                StatusCode::OK,
                ChannelsResponse {
                    data: channels.0.iter().map(|channel| channel.into()).collect(),
                    total: channels.1,
                    page: page,
                },
            )
        })
}
