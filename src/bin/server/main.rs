use std::{sync::Arc, time::Duration};

#[cfg(feature = "sqlite")]
use api::outbound::sqlite;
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
#[cfg(feature = "redis-catch")]
use axum_session::{SessionAnyPool, SessionConfig, SessionStore};
#[cfg(feature = "redis-catch")]
use redis::AsyncConnectionConfig;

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
    let catch = RedisCatching::new(config.redis_client.clone()).await?;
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
    let redis_client = redis::Client::open(config.redis_client.clone()).expect("Invalid Redis URL");
    let timeout = Duration::from_secs(5);
    let redis_config = AsyncConnectionConfig::new()
        .set_connection_timeout(Some(timeout))
        .set_response_timeout(Some(timeout));
    let redis_connection = redis_client
        .get_multiplexed_async_connection_with_config(&redis_config)
        .await?;
    tracing::info!("Redis session connection established");
    // Test Redis Connection
    let mut test_connection = redis_connection.clone();
    let pong: String = redis::cmd("PING").query_async(&mut test_connection).await?;
    tracing::info!("Redis PING = {}", pong);
    // Axum Session Store
    let redis_session_pool = RedisSessionPool::new(redis_client.clone());
    let session_pool = SessionAnyPool::new(redis_session_pool);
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
