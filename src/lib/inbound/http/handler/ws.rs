use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use serde::Serialize;

use crate::{
    domain::channels::{
        models::channel::ChannelMessage,
        ports::{ChannelSocket, UserService},
    },
    inbound::http::{
        AppState,
        response::{ApiError, ApiSuccess},
    },
};

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct WSResponseData {
    sender: String,
    content: String,
}

/// Create a new [User].
///
/// # Responses
///
/// - 201 Created: the [User] was successfully created.
/// - 422 Unprocessable entity: An [User] with the same name already exists.
pub async fn ws_publish<UB: UserService>(
    State(state): State<AppState<UB>>,
    Path(channel): Path<String>,
) -> Result<ApiSuccess<WSResponseData>, ApiError> {
    let content = "Hello".to_string();
    let msg = ChannelMessage {
        channel: channel.clone(),
        content: content.clone(),
    };
    &state.broker.publish(&msg);
    Ok(ApiSuccess::new(
        StatusCode::ACCEPTED,
        WSResponseData {
            sender: channel,
            content: content,
        },
    ))
}

/// Create a new [User].
///
/// # Responses
///
/// - 201 Created: the [User] was successfully created.
/// - 422 Unprocessable entity: An [User] with the same name already exists.
pub async fn ws_subs<UB: UserService>(
    State(state): State<AppState<UB>>,
    Path(channel): Path<String>,
) -> Result<ApiSuccess<WSResponseData>, ApiError> {
    let res = &state.broker.subscribe(&channel);
    Ok(ApiSuccess::new(
        StatusCode::ACCEPTED,
        WSResponseData {
            sender: channel,
            content: "DONE".to_string(),
        },
    ))
}
