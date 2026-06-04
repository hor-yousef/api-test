use std::{net::TcpListener, sync::Arc};

use axum::routing::get;

use crate::domain::channels::ports::UserService;

mod handler;
mod response;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpServerConfig<'a> {
    pub port: &'a str,
}
#[derive(Debug, Clone)]
struct AppState<US: UserService> {
    user_service: Arc<US>,
}
pub struct HttpServer {
    router: axum::Router,
    listener: TcpListener,
}
impl HttpServer {
    pub async fn new(
        user_service: impl UserService,
        config: HttpServerConfig<'_>,
    ) -> Result<Self, std::io::Error> {
        let trace_layers = tower_http::trace::TraceLayer::new_for_http().make_span_with(
            |request: &axum::extract::Request<_>| {
                let uri = request.uri();
                tracing::info_span!("http_request", method = ?request.method(), uri = %uri)
            },
        );
        let state = AppState {
            user_service: Arc::new(user_service),
        };
        let router = axum::Router::new()
            // .nest("/api", get(async || {}))
            .layer(trace_layers)
            .with_state(state);
        let lis = TcpListener::bind(format!("0.0.0.0:{}", config.port))?;
        Ok(Self {
            listener: lis,
            router: router,
        })
    }
}
