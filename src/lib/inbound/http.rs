use std::sync::Arc;

// use aide::axum::{ApiRouter, routing::get_with};
use aide::{
    axum::{
        ApiRouter,
        routing::{ApiMethodRouter, get_with, post_with},
    },
    openapi::{OpenApi, Tag},
    transform::TransformOpenApi,
};
use axum::{
    Extension, Json, RequestExt, Router,
    body::Body,
    extract::Path,
    http::{Request, StatusCode, header::AUTHORIZATION},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use axum_session::{SessionAnyPool, SessionLayer, SessionStore};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

use crate::{
    domain::channels::{models::user::Token, ports::UserService},
    inbound::{
        http::{
            docs::docs_routes,
            handler::{
                html::{
                    api_key_html::{
                        api_key_html, api_keys_html, create_get_api_key_html,
                        create_post_api_key_html, post_api_key_html,
                    },
                    auth_html::{login_html, login_html_submit, logout_html},
                    channels_html::{channel_html, channels_html, post_channel_html},
                    docs_html::get_docs,
                    index_html::index_html,
                    register_html::{post_register_user, register_user},
                    session_html::sessions_html,
                    users_html::{
                        post_create_user_html, post_user_html, user_form_html, users_html,
                    },
                },
                json::{
                    api_key::{
                        create_api_key, create_api_key_doc, get_api_key, get_api_key_doc,
                        get_api_keys, get_api_keys_doc,
                    },
                    auth::{login_docs, login_user},
                    channel::{
                        create_channel, create_channels_docs, delete_channel, get_channel,
                        get_channel_docs, get_channels, get_channels_docs, get_delete_docs,
                        update_channel, update_channel_docs,
                    },
                    create_user::{create_user, create_user_docs},
                    session::{get_sessions, get_sessions_docs, refresh_token, refresh_token_docs},
                    users::{get_user, get_user_docs, get_users, get_users_docs},
                },
                ws::{ws_docs, ws_handler, ws_publish, ws_publish_docs},
            },
            response::{ApiError, ApiErrorData, ApiResponseBody},
        },
        websocket_channel::InMemoryChannelBroker,
    },
};

mod docs;
mod handler;
mod handler_test;
mod response;

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: i64,
    pub session_id: i32,
}

async fn auth<U: UserService>(req: Request<Body>, next: Next, user_service: Arc<U>) -> Response {
    if let Some(api_key) = req
        .headers()
        .get("X-Auth-Key")
        .and_then(|h| h.to_str().ok())
    {
        let api_key = api_key.to_string();
        auth_api_key(req, next, user_service, api_key).await
    } else {
        auth_bearer(req, next, user_service).await
    }
}

async fn auth_bearer<U: UserService>(
    mut req: Request<Body>,
    next: Next,
    user_service: Arc<U>,
) -> Response {
    let err = ApiError::Unauthorized("Unauthorized Access".to_string());
    let Some(auth_header) = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
    else {
        return err.into_response();
    };
    let token_str = auth_header.strip_prefix("Bearer ").unwrap_or(auth_header);
    let token = match Token::new(token_str) {
        Ok(token) => token,
        Err(_) => return err.into_response(),
    };
    let user = match user_service.verify_identity(&token).await {
        Ok(id) => id,
        Err(_) => return err.into_response(),
    };
    req.extensions_mut().insert(AuthUser {
        user_id: user.0,
        session_id: user.1,
    });
    next.run(req).await
}

async fn auth_api_key<U: UserService>(
    mut req: Request<Body>,
    next: Next,
    user_service: Arc<U>,
    api_key_str: String,
) -> Response {
    let err = ApiError::Unauthorized("Unauthorized Access".to_string());

    let api_key = match uuid::Uuid::parse_str(&api_key_str) {
        Ok(api_key) => api_key,
        Err(_) => return err.into_response(),
    };

    let details = match user_service.get_valid_api_key_details(api_key).await {
        Ok(details) => details,
        Err(_) => return err.into_response(),
    };

    req.extensions_mut().insert(AuthUser {
        user_id: *details.user_id(),
        session_id: 0,
    });

    next.run(req).await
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
        session: SessionStore<SessionAnyPool>,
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
        let mut api = OpenApi::default();
        let router = ApiRouter::new()
            .nest_api_service("/docs", docs_routes(state.clone()))
            .merge(ui_route(session))
            .nest(
                "/api/v1",
                ApiRouter::new()
                    .nest("/auth", api_auth_routes())
                    .merge(api_routes(ser))
                    .merge(ws_route(Arc::clone(&websocket_channel), ser_ws))
                    .route("/health", get(async || "Waking Fine")),
            )
            .nest_service("/static", ServeDir::new("static"))
            .layer(trace_layers)
            .layer(body_limit)
            .finish_api_with(&mut api, api_docs)
            .layer(Extension(Arc::new(api)))
            .with_state(state);

        let lis = TcpListener::bind(format!("0.0.0.0:{}", config.port)).await?;
        tracing::info!("About to bind server on 0.0.0.0:{}", config.port);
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
fn api_auth_routes<UB: UserService>() -> ApiRouter<AppState<UB>> {
    ApiRouter::new()
        .api_route(
            "/register",
            post_with(create_user::<UB>, create_user_docs::<UB>),
        )
        .api_route("/login", post_with(login_user::<UB>, login_docs::<UB>))
        .api_route(
            "/refresh-token",
            post_with(refresh_token::<UB>, refresh_token_docs::<UB>),
        )
}

fn api_routes<UB: UserService>(user_ser: Arc<UB>) -> ApiRouter<AppState<UB>> {
    let ser = Arc::clone(&user_ser);
    ApiRouter::new()
        .api_route("/user", get_with(get_users::<UB>, get_users_docs::<UB>))
        .api_route("/user/{id}", get_with(get_user::<UB>, get_user_docs::<UB>))
        .api_route(
            "/channel",
            post_with(create_channel::<UB>, create_channels_docs::<UB>)
                .get_with(get_channels::<UB>, get_channels_docs::<UB>),
        )
        .api_route(
            "/channel/{id}",
            get_with(get_channel::<UB>, get_channel_docs::<UB>)
                .patch_with(update_channel::<UB>, update_channel_docs::<UB>)
                .delete_with(delete_channel::<UB>, get_delete_docs::<UB>),
        )
        .api_route(
            "/api-key",
            post_with(create_api_key::<UB>, create_api_key_doc::<UB>)
                .get_with(get_api_keys::<UB>, get_api_keys_doc::<UB>),
        )
        .api_route(
            "/api-key/{id}",
            get_with(get_api_key::<UB>, get_api_key_doc::<UB>),
        )
        .api_route(
            "/session",
            get_with(get_sessions::<UB>, get_sessions_docs::<UB>),
        )
        .layer(middleware::from_fn(move |req: Request<Body>, next| {
            let ser = Arc::clone(&ser);
            auth(req, next, ser)
        }))
}
fn ws_route<UB: UserService>(
    broker: Arc<InMemoryChannelBroker>,
    service: Arc<UB>,
) -> ApiRouter<AppState<UB>> {
    let ser = Arc::clone(&service);
    ApiRouter::new()
        .api_route(
            "/ws/{channel}",
            post_with(ws_publish::<UB>, ws_publish_docs::<UB>),
        )
        .api_route_with(
            "/ws/sub/{channel}",
            ApiMethodRouter::from(get(ws_handler::<UB>)),
            ws_docs,
        )
        .layer(middleware::from_fn(move |mut req: Request<Body>, next| {
            let b = Arc::clone(&broker);
            let s = Arc::clone(&ser);
            async move {
                let channel = match req.extract_parts::<Path<String>>().await {
                    Ok(Path(ch)) => ch,
                    Err(_) => {
                        return ApiError::BadRequest("channel name is not valid".to_string())
                            .into_response();
                    }
                };
                match b.get_channel_info(&channel) {
                    Some((required_auth, _)) => match required_auth {
                        true => auth(req, next, Arc::clone(&s)).await,
                        _ => next.run(req).await,
                    },
                    None => {
                        return ApiError::NotFound("Channel is not found".to_string())
                            .into_response();
                    }
                }
            }
        }))
}

fn ui_route<UB: UserService>(session: SessionStore<SessionAnyPool>) -> Router<AppState<UB>> {
    Router::new()
        .route("/", get(index_html::<UB>))
        .route("/channel", get(channels_html::<UB>))
        .route("/api-key", get(api_keys_html::<UB>))
        .route(
            "/api-key/create",
            get(create_get_api_key_html::<UB>).post(create_post_api_key_html::<UB>),
        )
        .route(
            "/channel/{id}/{mode}",
            get(channel_html::<UB>).post(post_channel_html::<UB>),
        )
        .route(
            "/api-key/{id}/{mode}",
            get(api_key_html::<UB>).post(post_api_key_html::<UB>),
        )
        .route(
            "/login",
            get(login_html::<UB>).post(login_html_submit::<UB>),
        )
        .route("/logout", post(logout_html::<UB>))
        .route(
            "/register",
            get(register_user::<UB>).post(post_register_user::<UB>),
        )
        .route("/doc", get(get_docs::<UB>))
        .route("/sessions", get(sessions_html::<UB>))
        .route("/user", get(users_html::<UB>))
        .route(
            "/user/{id}/{mode}",
            get(user_form_html::<UB>).post(post_user_html::<UB>),
        )
        .route("/user", post(post_create_user_html::<UB>))
        .layer(SessionLayer::new(session))
}

fn api_docs(api: TransformOpenApi) -> TransformOpenApi {
    api.title("Unlimited Realtime Channels")
        .summary("An API for managing unlimited realtime channels")
        // .description(include_str!("README.md"))
        .tag(Tag {
            name: "Unlimited Realtime Channels".into(),
            description: Some("Manage unlimited realtime channels".into()),
            ..Default::default()
        })
        .security_scheme(
            "ApiKey",
            aide::openapi::SecurityScheme::ApiKey {
                location: aide::openapi::ApiKeyLocation::Header,
                name: "X-Auth-Key".into(),
                description: Some("A key that is ignored.".into()),
                extensions: Default::default(),
            },
        )
        .security_scheme(
            "Bearer",
            aide::openapi::SecurityScheme::Http {
                scheme: "bearer".to_string(),
                bearer_format: Some("JWT".to_string()),
                description: Some("Enter your JWT token".to_string()),
                extensions: Default::default(),
            },
        )
        .default_response_with::<Json<ApiResponseBody<ApiErrorData>>, _>(|res| {
            res.example(ApiResponseBody::new_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error".to_string(),
            ))
        })
}
