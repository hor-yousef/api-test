use std::sync::Arc;

use aide::transform::{TransformOperation, TransformPathItem};
use axum::{
    Json,
    extract::{
        Path, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::StatusCode,
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    domain::channels::{models::channel::ChannelMessage, ports::UserService},
    inbound::http::{
        AppState,
        response::{ApiError, ApiErrorData, ApiResponseBody, ApiSuccess},
    },
};

#[derive(Clone, Debug, Serialize, PartialEq, Eq, JsonSchema)]
pub struct WSResponseData<T> {
    sender: String,
    content: T,
}
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, JsonSchema)]
pub struct WSMessageContentRequest {
    message: serde_json::Value,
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
    Json(content): Json<WSMessageContentRequest>,
) -> Result<ApiSuccess<WSResponseData<serde_json::Value>>, ApiError> {
    let content = content.message;
    let msg = ChannelMessage {
        channel: channel.clone(),
        content: content.clone(),
    };
    let _ = &state.broker.publish(&msg);
    Ok(ApiSuccess::new(
        StatusCode::ACCEPTED,
        WSResponseData {
            sender: channel,
            content: content,
        },
    ))
}
pub fn ws_publish_docs<UB>(op: TransformOperation) -> TransformOperation
where
    UB: UserService,
{
    op.description("Publish WS Message.")
        .security_requirement("Bearer")
        .response::<200, Json<WSResponseData<serde_json::Value>>>()
        .response_with::<401, Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.description("Unauthorized - Invalid or missing token")
                .example(ApiResponseBody::new_error(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized access".to_string(),
                ))
        })
}

/// Create a new [User].
///
/// # Responses
///
/// - 201 Created: the [User] was successfully created.
/// - 422 Unprocessable entity: An [User] with the same name already exists.
pub async fn ws_handler<UB: UserService>(
    State(state): State<AppState<UB>>,
    Path(channel): Path<String>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    let r_channel = Arc::new(channel);
    ws.on_upgrade(move |socket| handle_socket(socket, state, r_channel))
}
async fn handle_socket<UB: UserService>(
    socket: WebSocket,
    state: AppState<UB>,
    channel: Arc<String>,
) {
    let (mut sender, mut receiver) = socket.split();
    let local_broker = Arc::clone(&state.broker);
    let mut broker_stream = Box::pin(local_broker.subscribe(&channel));

    let send_fut = async move {
        while let Some(msg) = broker_stream.next().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    };

    let broker = state.broker.clone();
    let channel_name = Arc::clone(&channel);

    let recv_fut = async move {
        while let Some(res) = receiver.next().await {
            match res {
                Ok(Message::Text(text)) => {
                    let _ = broker.publish(&ChannelMessage {
                        channel: channel_name.to_string(),
                        content: text.to_string(),
                    });
                }
                Ok(Message::Close(_)) | Err(_) => break,
                Ok(_) => {}
            }
        }
    };

    tokio::select! {
        _ = send_fut => {},
        _ = recv_fut => {},
    }
}
pub fn ws_docs(api: TransformPathItem) -> TransformPathItem {
    api.summary("WebSocket endpoint")
        .description("Establishes a real-time WebSocket connection.")
}
