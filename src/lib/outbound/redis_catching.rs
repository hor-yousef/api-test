use std::time::Duration;

use chrono::{DateTime, Utc};
use redis::{AsyncConnectionConfig, AsyncTypedCommands, aio::MultiplexedConnection};
use serde::{Deserialize, Serialize};

use crate::domain::channels::{
    models::{
        channel::{Channel, ChannelTitle},
        user::{APIKey, APIKeyTitle, ViewUserDate},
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

#[derive(Serialize, Deserialize)]
struct APIKeyCatchingData {
    id: String,
    title: String,
    user_id: i64,
    disabled: bool,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl From<APIKey> for APIKeyCatchingData {
    fn from(value: APIKey) -> Self {
        APIKeyCatchingData {
            id: value.id().to_string(),
            title: value.title().to_string(),
            user_id: *value.user_id(),
            disabled: *value.disabled(),
            expires_at: *value.expires_at(),
            created_at: *value.created_at(),
        }
    }
}

impl From<APIKeyCatchingData> for APIKey {
    fn from(value: APIKeyCatchingData) -> Self {
        let title = APIKeyTitle::new(&value.title).unwrap();
        Self::new(
            value.user_id,
            title,
            value.created_at,
            value.expires_at,
            value.disabled,
            value.id,
        )
    }
}
#[derive(Clone)]
pub struct RedisCatching {
    conn: MultiplexedConnection,
}
impl RedisCatching {
    pub async fn new(redis_client_url: String) -> Result<Self, redis::RedisError> {
        let timeout = Duration::from_secs(5);
        let cfg = AsyncConnectionConfig::new()
            .set_connection_timeout(Some(timeout))
            .set_response_timeout(Some(timeout));
        let client = redis::Client::open(redis_client_url)?;
        let conn = client
            .get_multiplexed_async_connection_with_config(&cfg)
            .await?;
        Ok(Self { conn: conn })
    }
}
impl Catching for RedisCatching {
    #[allow(refining_impl_trait)]
    async fn reset_single_catching_key(&self, key: &str) {
        let mut conn = self.conn.clone();
        conn.del(key).await.ok();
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
        Ok(users.into_iter().map(Into::into).collect())
    }
    #[allow(refining_impl_trait)]
    async fn set_users(&self, key: &str, users: Vec<ViewUserDate>) {
        let users_data: Vec<UserCatchingData> = users.into_iter().map(Into::into).collect();
        let u: String = serde_json::to_string(&users_data).unwrap_or_default();
        let mut conn = self.conn.clone();
        conn.set(key, u).await.ok();
    }
    async fn get_channels(
        &self,
        key: &str,
    ) -> Result<(Vec<Channel>, i64), Box<dyn std::error::Error + Send + Sync>> {
        let total_key = format!("{}:{}", key, "total");
        let mut conn = self.conn.clone();
        let val: Option<String> = conn.get(key).await?;
        let Some(data) = val else {
            return Ok((vec![], 0));
        };
        let channel: Vec<ChannelCatchingData> = serde_json::from_str(&data)?;
        let total: Option<String> = conn.get(total_key).await?;
        Ok((
            channel.into_iter().map(Into::into).collect(),
            total.unwrap_or("0".to_string()).parse::<i64>().unwrap(),
        ))
    }
    #[allow(refining_impl_trait)]
    async fn set_channels(&self, key: &str, channels: Vec<Channel>, total: i64) {
        let total_key = format!("{}:{}", key, "total");
        let channels_data: Vec<ChannelCatchingData> =
            channels.into_iter().map(Into::into).collect();
        let c: String = serde_json::to_string(&channels_data).unwrap_or_default();
        let mut conn = self.conn.clone();
        conn.set(key, c).await.ok();
        conn.set(total_key, total).await.ok();
    }
    async fn get_api_keys(
        &self,
        key: &str,
    ) -> Result<Vec<APIKey>, Box<dyn std::error::Error + Send + Sync>> {
        let mut conn = self.conn.clone();
        let val: Option<String> = conn.get(key).await?;
        let Some(data) = val else {
            return Ok(vec![]);
        };
        let api_keys: Vec<APIKeyCatchingData> = serde_json::from_str(&data).unwrap_or_default();
        Ok(api_keys.into_iter().map(Into::into).collect())
    }
    #[allow(refining_impl_trait)]
    async fn set_api_keys(&self, key: &str, api_key: Vec<APIKey>) {
        let api_key_data: Vec<APIKeyCatchingData> = api_key.into_iter().map(Into::into).collect();
        let c: String = serde_json::to_string(&api_key_data).unwrap_or_default();
        let mut conn = self.conn.clone();
        conn.set(key, c).await.ok();
    }
    async fn get_api_key(
        &self,
        key: &str,
    ) -> Result<(Option<APIKey>, bool), Box<dyn std::error::Error + Send + Sync>> {
        let mut conn = self.conn.clone();
        let val = conn.get(key).await?;
        let Some(data) = val else {
            return Ok((None, false));
        };
        if data == "-1" {
            return Ok((None, true));
        } else {
            let Some(api_key): Option<APIKeyCatchingData> = serde_json::from_str(&data)? else {
                return Ok((None, false));
            };
            return Ok((Some(api_key.into()), false));
        }
    }
    #[allow(refining_impl_trait)]
    async fn set_api_key(&self, key: &str, api_key: Option<APIKey>) {
        let mut conn = self.conn.clone();
        match api_key {
            None => {
                conn.set_ex(key, "-1", 60 * 3).await.ok();
            }
            Some(val) => {
                let api: APIKeyCatchingData = val.into();
                let data = serde_json::to_string(&api);
                if !data.is_err() {
                    conn.set_ex(key, &data.unwrap(), 60 * 3).await.ok();
                }
            }
        };
    }
}
