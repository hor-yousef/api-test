use std::sync::Arc;

#[cfg(feature = "sqlite")]
use api::outbound::sqlite;
#[cfg(feature = "moka-catch")]
use api::outbound::{moka_catching::MokaCatching, moka_session::MokaSessionPool};
use api::{
    config::Config,
    domain::channels::services::Service,
    inbound::{
        http::{HttpServer, HttpServerConfig},
        websocket_channel::InMemoryChannelBroker,
    },
    outbound::{
        jwt_token::JWTTokenAuthentication, password_hash::PasswordHash, prometheus::Prometheus,
    },
};

#[cfg(feature = "redis-catch")]
use api::outbound::{redis_catching::RedisCatching, redis_session::RedisSessionPool};
use axum_session::{SessionAnyPool, SessionConfig, SessionStore};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let config = Config::from_env()?;
    tracing_subscriber::fmt::init();
    // PostgreSQL
    #[cfg(feature = "postgres")]
    let db = postgres::PostgreSQL::new(&config.database_url).await?;
    #[cfg(feature = "sqlite")]
    let db = sqlite::Sqlite::new(&config.database_url).await?;
    // Other services
    let prometheus = Prometheus::new();
    let pass_hash = PasswordHash::new(config.password_salt);
    let ws = Arc::new(InMemoryChannelBroker::new());
    let jwt_auth = JWTTokenAuthentication::new(config.jwt_token_secret);
    // Redis Catching
    tracing::info!("BEFORE RedisCatching");
    #[cfg(feature = "redis-catch")]
    let catch = RedisCatching::new(config.redis_client.clone()).await?;
    #[cfg(feature = "moka-catch")]
    let catch = MokaCatching::new(64);
    tracing::info!("AFTER RedisCatching");
    // Domain Service
    tracing::info!("BEFORE Service::new");
    let user_ser = Service::new(db, prometheus, pass_hash, jwt_auth, Arc::clone(&ws), catch).await;
    tracing::info!("AFTER Service::new");
    // HTTP Server Config
    let http_server_cfg = HttpServerConfig {
        port: &config.server_port,
    };
    // Redis Session Connection
    tracing::info!("BEFORE Redis Session Connection");
    #[cfg(feature = "redis-catch")]
    let redis_client = redis::Client::open(config.redis_client.clone()).expect("Invalid Redis URL");

    tracing::info!("Redis session connection established");
    // Axum Session Store
    #[cfg(feature = "redis-catch")]
    let session_pool = RedisSessionPool::new(redis_client.clone());
    #[cfg(feature = "moka-catch")]
    let session_pool = MokaSessionPool::new(64);

    let session_pool = SessionAnyPool::new(session_pool);
    let session_config = SessionConfig::default();
    let session_store =
        SessionStore::<SessionAnyPool>::new(Some(session_pool), session_config).await?;
    tracing::info!("Redis session store initialized");
    // HTTP Server
    tracing::info!("BEFORE HttpServer::new");
    let http_server = HttpServer::new(
        Arc::new(user_ser),
        http_server_cfg,
        Arc::clone(&ws),
        session_store,
    )
    .await?;
    tracing::info!("AFTER HttpServer::new");
    // Run
    http_server.run().await?;

    Ok(())
}
