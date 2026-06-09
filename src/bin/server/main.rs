use api::{
    config::Config,
    domain::channels::{ports::UserMetrics, services::Service},
    inbound::http::{HttpServer, HttpServerConfig},
    outbound::{password_hash::PasswordHash, postgres::PostgreSQL, prometheus::Prometheus},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    tracing_subscriber::fmt::init();
    let postgres = PostgreSQL::new(&config.database_url).await?;
    let prometheus = Prometheus::new();
    let pass_hash = PasswordHash::new();
    let user_ser = Service::new(postgres, prometheus, pass_hash);
    let http_server_cfg = HttpServerConfig {
        port: &config.server_port,
    };
    let http_server = HttpServer::new(user_ser, http_server_cfg);
    http_server.run().await;
    Ok(())
}
