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
    let catch = RedisCatching::new(config.redis_client).await?;
    let user_ser = Service::new(
        postgres,
        prometheus,
        pass_hash,
        jwt_auth,
        Arc::clone(&ws),
        catch,
    )
    .await;
    let http_server_cfg = HttpServerConfig {
        port: &config.server_port,
    };
    let http_server = HttpServer::new(Arc::new(user_ser), http_server_cfg, Arc::clone(&ws)).await?;
    http_server.run().await?;
    Ok(())
}
