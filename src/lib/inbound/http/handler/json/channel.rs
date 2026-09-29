use aide::transform::TransformOperation;
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    domain::channels::{
        models::channel::{
            Channel, ChannelErrorRequest, ChannelTitle, ChannelTitleError, CreateChannelRequest,
            UpdateChannelRequest,
        },
        ports::UserService,
    },
    inbound::http::{
        AppState, AuthUser,
        response::{ApiError, ApiErrorData, ApiResponseBody, ApiSuccess, AppJson},
    },
};
#[derive(Debug, Clone, Error)]
enum ParseCreateChannelRequestError {
    #[error(transparent)]
    ChannelTitle(#[from] ChannelTitleError),
}

#[derive(Deserialize, JsonSchema)]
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
pub struct ChannelResponseData {
    #[schemars(example = "1")]
    pub id: i64,
    #[schemars(example = "Demo".to_string())]
    pub title: String,
    #[schemars(example = true)]
    pub disabled: bool,
    #[schemars(example = "1")]
    pub user_id: i64,
    #[schemars(example = true)]
    pub required_auth: bool,
}
#[derive(Serialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct ChannelsResponse {
    data: Vec<ChannelResponseData>,
    #[schemars(example = "0")]
    total: i64,
    #[schemars(example = "10")]
    page: i64,
}

impl From<&Channel> for ChannelResponseData {
    fn from(value: &Channel) -> Self {
        Self {
            id: value.id(),
            title: value.title().to_string(),
            disabled: value.disabled(),
            user_id: value.user_id(),
            required_auth: value.required_auth(),
        }
    }
}
#[derive(Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct CreateChannelRequestBody {
    #[schemars(example = "Demo".to_string())]
    pub title: String,
    #[schemars(example = false)]
    pub disabled: bool,
    #[schemars(example = false)]
    pub required_auth: Option<bool>,
}

#[derive(Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct UpdateChannelRequestBody {
    #[schemars(example = "Demo".to_string())]
    pub title: Option<String>,
    #[schemars(example = false)]
    pub disabled: Option<bool>,
    #[schemars(example = false)]
    pub required_auth: Option<bool>,
}

impl From<ChannelErrorRequest> for ApiError {
    fn from(value: ChannelErrorRequest) -> Self {
        match value {
            ChannelErrorRequest::NotAllowed => {
                Self::UnprocessableEntity(format!("not allow to access this resource").to_string())
            }
            ChannelErrorRequest::NotFound => {
                Self::NotFound(format!("Channel not found").to_string())
            }
            ChannelErrorRequest::Duplicated => Self::UnprocessableEntity(
                format!("Channel title already use, Please choose anther one").to_string(),
            ),
            ChannelErrorRequest::Unknown(cause) => {
                tracing::error!("{:?}", cause);
                ApiError::InternalServerError(cause.to_string())
            }
        }
    }
}

impl CreateChannelRequestBody {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(
        &self,
        user_id: i64,
    ) -> Result<CreateChannelRequest, ParseCreateChannelRequestError> {
        let title = ChannelTitle::new(self.title.to_string())?;

        Ok(CreateChannelRequest::new(
            title,
            self.disabled,
            user_id,
            self.required_auth.unwrap_or_default(),
        ))
    }
}

impl UpdateChannelRequestBody {
    /// Converts the HTTP request body into a domain request.
    fn try_into_domain(
        &self,
        user_id: i64,
    ) -> Result<UpdateChannelRequest, ParseCreateChannelRequestError> {
        let title = self.title.as_deref().unwrap_or("").to_string();
        let title = ChannelTitle::new(title)?;
        Ok(UpdateChannelRequest::new(
            Some(title),
            self.disabled,
            self.required_auth,
            user_id,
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
    Extension(user): Extension<AuthUser>,
    AppJson(body): AppJson<CreateChannelRequestBody>,
) -> Result<ApiSuccess<ChannelResponseData>, ApiError> {
    let domain_req = body.try_into_domain(user.user_id)?;
    state
        .user_service
        .create_channel(&domain_req)
        .await
        .map_err(ApiError::from)
        .map(|ref channel| ApiSuccess::new(StatusCode::CREATED, channel.into()))
}

pub fn create_channels_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Create a Channel.")
        .security_requirement("Bearer")
        .response::<200, Json<Vec<ChannelsResponse>>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Channel Title should be unique")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "Channel title already use, Please choose anther one".to_string(),
                ))
        })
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
    Extension(auth): Extension<AuthUser>,
) -> Result<ApiSuccess<ChannelsResponse>, ApiError> {
    let page = params.page.unwrap_or_else(|| 1);
    let user_id = auth.user_id;
    state
        .user_service
        .get_all_channel(page, user_id.into())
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
pub fn get_channels_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Get all Channels.")
        .security_requirement("Bearer")
        .response::<200, Json<Vec<ChannelsResponse>>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
}

#[derive(Deserialize, JsonSchema)]
pub struct SelectChannel {
    pub id: u32,
}
pub async fn get_channel<US>(
    State(state): State<AppState<US>>,
    Path(path): Path<SelectChannel>,
) -> Result<ApiSuccess<ChannelResponseData>, ApiError>
where
    US: UserService,
{
    let data = state
        .user_service
        .get_channel_details(path.id.try_into().unwrap())
        .await?;
    Ok(ApiSuccess::new(StatusCode::OK, (&data).into()))
}

pub fn get_channel_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Get all users.")
        .security_requirement("Bearer")
        .response::<200, Json<ChannelResponseData>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
        .response_with::<404, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("User not found")
                .example(ApiResponseBody::new_error(
                    StatusCode::NOT_FOUND,
                    "User not found".to_string(),
                ))
        })
}
/// Update [Channel].
///
/// # Responses
///
/// - 201 Updated: the [Channel] was successfully updated.
/// - 422 Unprocessable entity: An [Channel] with the same name already exists.
pub async fn update_channel<UB: UserService>(
    State(state): State<AppState<UB>>,
    Path(path): Path<SelectChannel>,
    Extension(user): Extension<AuthUser>,
    AppJson(body): AppJson<UpdateChannelRequestBody>,
) -> Result<ApiSuccess<ChannelResponseData>, ApiError> {
    let domain_req = body.try_into_domain(user.user_id)?;
    state
        .user_service
        .update_channel_by_id(path.id, domain_req)
        .await
        .map_err(ApiError::from)
        .map(|ref channel| ApiSuccess::new(StatusCode::OK, channel.into()))
}

pub fn update_channel_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Update Channel.")
        .security_requirement("Bearer")
        .response::<200, Json<ChannelResponseData>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
        .response_with::<422, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Channel Title should be unique")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "Channel title already use, Please choose anther one".to_string(),
                ))
        })
}

pub async fn delete_channel<US>(
    State(state): State<AppState<US>>,
    Path(path): Path<SelectChannel>,
    Extension(user): Extension<AuthUser>,
) -> Result<ApiSuccess<u32>, ApiError>
where
    US: UserService,
{
    let id = path.id;
    state
        .user_service
        .delete_channel_by_id(path.id.try_into().unwrap(), user.user_id)
        .await?;
    Ok(ApiSuccess::new(StatusCode::OK, id))
}

pub fn get_delete_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Delete Channel.")
        .security_requirement("Bearer")
        .response::<200, Json<u32>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
        .response_with::<404, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Channel Not found")
                .example(ApiResponseBody::new_error(
                    StatusCode::NOT_FOUND,
                    "Channel Not found".to_string(),
                ))
        })
}
