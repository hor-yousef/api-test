use core::error;
use std::env;

const DATABASE_URL_KEY: &str = "DATABASE_URL";
const SERVER_PORT_KEY: &str = "SERVER_PORT";
const PASSWORD_SALT_KEY: &str = "PASSWORD_SALT";
const JWT_TOKEN_SECRET: &str = "JWT_TOKEN_SECRET";
const REDIS_CLIENT: &str = "REDIS_CLIENT";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub server_port: String,
    pub database_url: String,
    pub password_salt: String,
    pub jwt_token_secret: String,
    pub redis_client: String,
}
impl Config {
    pub fn from_env() -> Result<Config, Box<dyn error::Error>> {
        let server_port = load_env(SERVER_PORT_KEY).unwrap_or("8080".to_string());
        let database_url =
            load_env(DATABASE_URL_KEY).unwrap_or("sqlite:./db/unlimited_channel.db".to_string());
        let password_salt =
            load_env(PASSWORD_SALT_KEY).unwrap_or("c29tZXNlY3JldHZhbHVl".to_string());
        let jwt_token_secret =
            load_env(JWT_TOKEN_SECRET).unwrap_or("c29tZXNlY3JldHZhbHVl".to_string());
        let redis_client = load_env(REDIS_CLIENT).unwrap_or("".to_string());
        Ok(Config {
            server_port,
            database_url,
            password_salt,
            jwt_token_secret,
            redis_client,
        })
    }
}
fn load_env(key: &str) -> Result<String, Box<dyn error::Error>> {
    env::var(key).map_err(|e| {
        let msg = format!("failed to load environment variable {}: {}", key, e);
        msg.into()
    })
}
