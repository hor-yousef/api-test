use std::sync::Arc;

use axum::{
    RequestExt, Router,
    body::Body,
    extract::Path,
    http::{Request, StatusCode, header::AUTHORIZATION},
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
};
use tokio::net::TcpListener;

use crate::{
    domain::channels::{models::user::Token, ports::UserService},
    inbound::{
        http::handler::{
            channel::{create_channel, get_channels},
            create_user::{create_user, login_user},
            get_users::get_users,
            ws::{ws_handler, ws_publish},
        },
        websocket_channel::InMemoryChannelBroker,
    },
};

mod handler;
mod response;
async fn auth(
    req: Request<Body>,
    next: Next,
    user_service: impl UserService,
) -> Result<Response, StatusCode> {
    let Some(auth_header) = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
    else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    let token = Token::new(auth_header).map_err(|_| StatusCode::UNAUTHORIZED)?;
    if user_service
        .verify_identity(&token)
        .await
        .map_err(|_| StatusCode::UNAUTHORIZED)?
    {
        Ok(next.run(req).await)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpServerConfig<'a> {
    pub port: &'a str,
}
#[derive(Debug, Clone)]
struct AppState<US: UserService> {
    user_service: Arc<US>,
    broker: Arc<InMemoryChannelBroker>,
}
pub struct HttpServer {
    router: axum::Router,
    listener: TcpListener,
}
impl HttpServer {
    pub async fn new(
        user_service: impl UserService,
        config: HttpServerConfig<'_>,
        websocket_channel: Arc<InMemoryChannelBroker>,
    ) -> Result<Self, std::io::Error> {
        let trace_layers = tower_http::trace::TraceLayer::new_for_http().make_span_with(
            |request: &axum::extract::Request<_>| {
                let uri = request.uri();
                tracing::info_span!("http_request", method = ?request.method(), uri = %uri)
            },
        );
        let ser = user_service.clone();
        let ser_ws = user_service.clone();
        let state = AppState {
            user_service: Arc::new(user_service),
            broker: websocket_channel,
        };
        let router = axum::Router::new()
            .nest(
                "/api/v1",
                Router::new()
                    .nest("/auth", api_auth_routes())
                    .merge(api_routes(ser))
                    .merge(ws_route(ser_ws)),
            )
            .layer(trace_layers)
            .with_state(state);

        let lis = TcpListener::bind(format!("0.0.0.0:{}", config.port)).await?;
        Ok(Self {
            listener: lis,
            router: router,
        })
    }
    pub async fn run(self) -> std::io::Result<()> {
        tracing::debug!("listening on {}", self.listener.local_addr().unwrap());
        axum::serve(self.listener, self.router).await?;
        Ok(())
    }
}
fn api_auth_routes<UB: UserService>() -> Router<AppState<UB>> {
    Router::new()
        .route("/register", post(create_user::<UB>))
        .route("/login", post(login_user::<UB>))
}

fn api_routes<UB: UserService>(user_ser: UB) -> Router<AppState<UB>> {
    let ser = user_ser.clone();
    Router::new()
        .route("/users", get(get_users::<UB>))
        .route("/channel", post(create_channel::<UB>))
        .route("/channels", get(get_channels::<UB>))
        .layer(middleware::from_fn(move |req: Request<Body>, next| {
            let ser = ser.clone();
            auth(req, next, ser)
        }))
}
fn ws_route<UB: UserService + 'static>(state: UB) -> Router<AppState<UB>> {
    Router::new()
        .route("/ws/{channel}", post(ws_publish::<UB>))
        .route("/ws/sub/{channel}", get(ws_handler::<UB>))
    // .layer(middleware::from_fn(move |req: Request<Body>, next| {
    //     let ser = state.clone();
    //     async move {
    //         let channel = match req.extract_parts::<Path<String>>().await {
    //             Ok(Path(ch)) => ch,
    //             Err(_) => return Err(StatusCode::BAD_REQUEST),
    //         };

    //         let broker = state.broker.clone();
    //         let user_service = state.user_service.clone();

    //         auth(req, next, user_service).await
    //     }
    // }))
}
