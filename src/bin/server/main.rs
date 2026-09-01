use std::sync::Arc;

use api::{
    config::Config,
    domain::channels::services::Service,
    inbound::{
        http::{HttpServer, HttpServerConfig},
        websocket_channel::InMemoryChannelBroker,
    },
    outbound::{
        jwt_token::JWTTokenAuthentication, password_hash::PasswordHash, postgres::PostgreSQL,
        prometheus::Prometheus, redis_catching::RedisCatching,
    },
};
use axum_session::{SessionConfig, SessionStore};
use axum_session_redispool::SessionRedisPool;
use redis_pool::RedisPool;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let config = Config::from_env()?;
    tracing_subscriber::fmt::init();
    let postgres = PostgreSQL::new(&config.database_url).await?;
    let prometheus = Prometheus::new();
    let pass_hash = PasswordHash::new(config.password_salt);
    let ws = Arc::new(InMemoryChannelBroker::new());
    let jwt_auth = JWTTokenAuthentication::new(config.jwt_token_secret);
    tracing::info!("BEFORE RedisCatching");

    let catch = RedisCatching::new(config.redis_client.clone()).await?;

    tracing::info!("AFTER RedisCatching");
    tracing::info!("BEFORE Service::new");

    let user_ser = Service::new(
        postgres,
        prometheus,
        pass_hash,
        jwt_auth,
        Arc::clone(&ws),
        catch,
    )
    .await;

    tracing::info!("AFTER Service::new");
    let http_server_cfg = HttpServerConfig {
        port: &config.server_port,
    };
    tracing::info!("BEFORE RedisCatching Client");
    let client = redis::Client::open(config.redis_client).expect("Invalid Redis URL");
    tracing::info!("AFTER RedisCatching Client");
    let session_pool = SessionRedisPool::from(RedisPool::from(client));
    let config = SessionConfig::default();

    let session_store = SessionStore::<SessionRedisPool>::new(Some(session_pool), config).await?;
    tracing::info!("BEFORE HttpServer::new");

    let http_server = HttpServer::new(
        Arc::new(user_ser),
        http_server_cfg,
        Arc::clone(&ws),
        session_store,
    )
    .await?;

    tracing::info!("AFTER HttpServer::new");
    http_server.run().await?;
    Ok(())
}
