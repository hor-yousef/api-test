use axum::{
    extract::{
        Path, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::StatusCode,
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;

use crate::{
    domain::channels::{models::channel::ChannelMessage, ports::UserService},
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
    let _ = &state.broker.publish(&msg);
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
    let _ = &state.broker.subscribe(&channel);
    Ok(ApiSuccess::new(
        StatusCode::SWITCHING_PROTOCOLS,
        WSResponseData {
            sender: channel.clone(),
            content: "DONE".to_string(),
        },
    ))
}

pub async fn ws_handler<UB: UserService>(
    ws: WebSocketUpgrade,
    State(state): State<AppState<UB>>,
    Path(channel): Path<String>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state, channel))
}
async fn handle_socket<UB: UserService>(socket: WebSocket, state: AppState<UB>, channel: String) {
    let (mut sender, mut receiver) = socket.split();

    let mut broker_stream = Box::pin(state.broker.subscribe(&channel));

    let send_task = tokio::spawn(async move {
        while let Some(msg) = broker_stream.next().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    let broker = state.broker.clone();
    let channel_name = channel.clone();

    let recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            let _ = broker.publish(&ChannelMessage {
                channel: channel_name.clone(),
                content: text.to_string(),
            });
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }
}
