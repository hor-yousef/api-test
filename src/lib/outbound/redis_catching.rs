use redis::aio::ConnectionManager;

use crate::domain::channels::ports::Catching;
#[derive(Clone)]
pub struct RedisCatching {
    conn: ConnectionManager,
}
impl RedisCatching {
    pub async fn new(redis_client_url: String) -> Result<Self, redis::RedisError> {
        let client = redis::Client::open(redis_client_url)?;
        let conn = ConnectionManager::new(client).await?;
        Ok(Self { conn })
    }
}
impl Catching for RedisCatching {
    async fn get_all_users(
        &self,
    ) -> Result<Vec<crate::domain::channels::models::user::User>, Box<dyn std::error::Error>> {
        todo!()
    }
}
