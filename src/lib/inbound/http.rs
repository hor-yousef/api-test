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
use tower_http::services::ServeDir;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    domain::channels::{models::user::Token, ports::UserService},
    inbound::{
        http::handler::{
            api_key::create_api_key,
            channel::{create_channel, get_channels},
            channels_html::channels_html,
            create_user::create_user,
            get_users::get_users,
            session::refresh_token,
            user_login::login_user,
            ws::{ws_handler, ws_publish},
        },
        websocket_channel::InMemoryChannelBroker,
    },
};

mod handler;
mod handler_test;
mod response;

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: i64,
}
async fn auth<U: UserService>(
    mut req: Request<Body>,
    next: Next,
    user_service: Arc<U>,
) -> Result<Response, StatusCode> {
    let Some(auth_header) = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|header| header.to_str().ok())
    else {
        return Err(StatusCode::UNAUTHORIZED);
    };

    let mut token = Token::new(auth_header).map_err(|_| StatusCode::UNAUTHORIZED)?;
    let has_barer = auth_header.contains("Bearer ");

    if has_barer {
        token = Token::new(&auth_header[7..]).map_err(|_| StatusCode::UNAUTHORIZED)?;
    }
    let result = user_service
        .verify_identity(&token)
        .await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    req.extensions_mut().insert(AuthUser { user_id: result });
    Ok(next.run(req).await)
    // } else {
    //     Err(StatusCode::UNAUTHORIZED)
    // }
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
        user_service: Arc<impl UserService>,
        config: HttpServerConfig<'_>,
        websocket_channel: Arc<InMemoryChannelBroker>,
    ) -> Result<Self, std::io::Error> {
        let trace_layers = tower_http::trace::TraceLayer::new_for_http().make_span_with(
            |request: &axum::extract::Request<_>| {
                let uri = request.uri();
                tracing::info_span!("http_request", method = ?request.method(), uri = %uri)
            },
        );
        let ser = Arc::clone(&user_service);
        let ser_ws = Arc::clone(&user_service);
        let state = AppState {
            user_service: user_service,
            broker: Arc::clone(&websocket_channel),
        };
        let body_limit = tower_http::limit::RequestBodyLimitLayer::new(10 * 1024);
        // let rate_limit = RateLimitLayer::new(100, Duration::from_secs(1));
        let (router, api) = OpenApiRouter::new().split_for_parts();
        let router = router
            .merge(ui_route())
            .merge(SwaggerUi::new("/swagger-ui").url("/api/openapi.json", api))
            .nest(
                "/api/v1",
                Router::new()
                    .nest("/auth", api_auth_routes())
                    .merge(api_routes(ser))
                    .merge(ws_route(Arc::clone(&websocket_channel), ser_ws))
                    .route("/health", get(async || "Waking Fine")),
            )
            .nest_service("/static", ServeDir::new("static"))
            .layer(trace_layers)
            .layer(body_limit)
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
        .route("/refresh-token", post(refresh_token::<UB>))
}

fn api_routes<UB: UserService>(user_ser: Arc<UB>) -> Router<AppState<UB>> {
    let ser = Arc::clone(&user_ser);
    Router::new()
        .route("/users", get(get_users::<UB>))
        .route("/channel", post(create_channel::<UB>))
        .route("/channel", get(get_channels::<UB>))
        .route("/api-key", post(create_api_key::<UB>))
        .layer(middleware::from_fn(move |req: Request<Body>, next| {
            let ser = Arc::clone(&ser);
            auth(req, next, ser)
        }))
}
fn ws_route<UB: UserService>(
    broker: Arc<InMemoryChannelBroker>,
    service: Arc<UB>,
) -> Router<AppState<UB>> {
    let ser = Arc::clone(&service);
    Router::new()
        .route("/ws/{channel}", post(ws_publish::<UB>))
        .route("/ws/sub/{channel}", get(ws_handler::<UB>))
        .layer(middleware::from_fn(move |mut req: Request<Body>, next| {
            let b = Arc::clone(&broker);
            let s = Arc::clone(&ser);
            async move {
                let channel = match req.extract_parts::<Path<String>>().await {
                    Ok(Path(ch)) => ch,
                    Err(_) => return Err(StatusCode::BAD_REQUEST),
                };
                match b.get_channel_info(&channel) {
                    Some((required_auth, _)) => match required_auth {
                        true => auth(req, next, Arc::clone(&s)).await,
                        _ => Ok(next.run(req).await),
                    },
                    None => return Err(StatusCode::NOT_FOUND),
                }
            }
        }))
}

fn ui_route<UB: UserService>() -> Router<AppState<UB>> {
    Router::new().route("/channel", get(channels_html::<UB>))
}
