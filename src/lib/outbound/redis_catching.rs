use redis::{AsyncTypedCommands, aio::ConnectionManager};
use serde::{Deserialize, Serialize};

use crate::domain::channels::{
    models::{
        channel::{Channel, ChannelTitle},
        user::ViewUserDate,
    },
    ports::Catching,
};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct UserCatchingData {
    id: i64,
    username: String,
    first_name: String,
    last_name: Option<String>,
    email: String,
}

impl From<UserCatchingData> for ViewUserDate {
    fn from(data: UserCatchingData) -> Self {
        ViewUserDate::new(
            data.email,
            data.first_name,
            data.last_name.unwrap_or_default(),
            data.username,
            data.id,
        )
    }
}
impl From<ViewUserDate> for UserCatchingData {
    fn from(data: ViewUserDate) -> Self {
        UserCatchingData {
            id: *data.id(),
            username: data.username().to_string(),
            first_name: data.first_name().to_string(),
            last_name: Some(data.last_name().to_string()),
            email: data.email().to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
struct ChannelCatchingData {
    id: i64,
    title: String,
    disabled: bool,
    user_id: i64,
    required_auth: bool,
}

impl From<ChannelCatchingData> for Channel {
    fn from(data: ChannelCatchingData) -> Self {
        Channel::new(
            ChannelTitle::new(data.title).unwrap(),
            data.disabled,
            data.user_id,
            data.id,
            data.required_auth,
        )
    }
}
impl From<Channel> for ChannelCatchingData {
    fn from(data: Channel) -> Self {
        ChannelCatchingData {
            id: data.id(),
            disabled: data.disabled(),
            title: data.title().to_string(),
            user_id: data.user_id(),
            required_auth: data.required_auth(),
        }
    }
}
#[derive(Clone)]
pub struct RedisCatching {
    conn: ConnectionManager,
}
impl RedisCatching {
    pub async fn new(redis_client_url: String) -> Result<Self, redis::RedisError> {
        let client = redis::Client::open(redis_client_url)?;
        let conn = ConnectionManager::new(client).await?;
        Ok(Self { conn: conn })
    }
}
impl Catching for RedisCatching {
    async fn get_users(
        &self,
        key: &str,
    ) -> Result<Vec<ViewUserDate>, Box<dyn std::error::Error + Send + Sync>> {
        let mut conn = self.conn.clone();
        let val: Option<String> = conn.get(key).await?;
        let Some(data) = val else {
            return Ok(vec![]);
        };
        let users: Vec<UserCatchingData> = serde_json::from_str(&data)?;
        drop(conn);
        Ok(users.into_iter().map(Into::into).collect())
    }
    #[allow(refining_impl_trait)]
    async fn set_users(&self, key: &str, users: Vec<ViewUserDate>) {
        let users_data: Vec<UserCatchingData> = users.into_iter().map(Into::into).collect();
        let u: String = serde_json::to_string(&users_data).unwrap_or_default();
        let mut conn = self.conn.clone();
        conn.set(key, u).await.ok();
        drop(conn);
    }
    async fn get_channels(
        &self,
        key: &str,
    ) -> Result<Vec<Channel>, Box<dyn std::error::Error + Send + Sync>> {
        let mut conn = self.conn.clone();
        let val: Option<String> = conn.get(key).await?;
        let Some(data) = val else {
            return Ok(vec![]);
        };
        let channel: Vec<ChannelCatchingData> = serde_json::from_str(&data)?;
        drop(conn);
        Ok(channel.into_iter().map(Into::into).collect())
    }
    #[allow(refining_impl_trait)]
    async fn set_channels(&self, key: &str, channels: Vec<Channel>) {
        let channels_data: Vec<ChannelCatchingData> =
            channels.into_iter().map(Into::into).collect();
        let c: String = serde_json::to_string(&channels_data).unwrap_or_default();
        let mut conn = self.conn.clone();
        conn.set(key, c).await.ok();
        drop(conn);
    }

    #[allow(refining_impl_trait)]
    async fn reset_catching_key(&self, pattern: &str) {
        let mut conn = self.conn.clone();
        let mut cursor = 0;
        loop {
            let (next_cursor, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(pattern)
                .arg("COUNT")
                .arg(100)
                .query_async(&mut conn)
                .await
                .unwrap();
            if !keys.is_empty() {
                redis::cmd("DEL")
                    .arg(&keys)
                    .query_async::<()>(&mut conn)
                    .await
                    .unwrap();
            }

            cursor = next_cursor;

            if cursor == 0 {
                break;
            }
        }
    }
}
