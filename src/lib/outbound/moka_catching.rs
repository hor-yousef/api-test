use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use moka::{Expiry, future::Cache};
use regex::Regex;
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
#[derive(Clone, PartialEq)]
pub struct CachedValue {
    pub value: String,
    pub ttl: Option<Duration>,
}

pub struct MokaExpiry;

impl Expiry<String, CachedValue> for MokaExpiry {
    fn expire_after_create(
        &self,
        _key: &String,
        value: &CachedValue,
        _created_at: Instant,
    ) -> Option<Duration> {
        value.ttl
    }
}
#[derive(Clone)]
pub struct MokaCatching {
    cache: Cache<String, CachedValue>,
}
impl MokaCatching {
    pub fn new(max_capacity: u64) -> Self {
        let cache = Cache::builder()
            .max_capacity(max_capacity)
            .expire_after(MokaExpiry)
            .build();

        Self { cache }
    }
}
impl Catching for MokaCatching {
    #[allow(refining_impl_trait)]
    async fn reset_single_catching_key(&self, key: &str) {
        self.cache.invalidate(key).await;
    }
    #[allow(refining_impl_trait)]
    async fn reset_catching_key(&self, pattern: &str) {
        let regex = Regex::new(pattern).unwrap();
        for (key, _) in self.cache.iter() {
            if regex.is_match(key.as_str()) {
                self.cache.invalidate(key.as_ref()).await;
            }
        }
        self.cache.run_pending_tasks().await;
    }
    async fn get_users(
        &self,
        key: &str,
    ) -> Result<Vec<ViewUserDate>, Box<dyn std::error::Error + Send + Sync>> {
        let val: Option<CachedValue> = self.cache.get(key).await;
        let Some(data) = val else {
            return Ok(vec![]);
        };
        let users: Vec<UserCatchingData> = serde_json::from_str(&data.value)?;
        Ok(users.into_iter().map(Into::into).collect())
    }
    #[allow(refining_impl_trait)]
    async fn set_users(&self, key: &str, users: Vec<ViewUserDate>) {
        let users_data: Vec<UserCatchingData> = users.into_iter().map(Into::into).collect();
        let u: String = serde_json::to_string(&users_data).unwrap_or_default();
        self.cache
            .insert(
                key.to_string(),
                CachedValue {
                    value: u,
                    ttl: None,
                },
            )
            .await;
    }
    async fn get_channels(
        &self,
        key: &str,
    ) -> Result<(Vec<Channel>, i64), Box<dyn std::error::Error + Send + Sync>> {
        let total_key = format!("{}:{}", key, "total");
        let val: Option<CachedValue> = self.cache.get(key).await;
        let Some(data) = val else {
            return Ok((vec![], 0));
        };
        let channel: Vec<ChannelCatchingData> = serde_json::from_str(&data.value)?;
        let total: Option<CachedValue> = self.cache.get(&total_key.to_string()).await;
        Ok((
            channel.into_iter().map(Into::into).collect(),
            total
                .unwrap_or(CachedValue {
                    value: "0".to_string(),
                    ttl: None,
                })
                .value
                .parse::<i64>()
                .unwrap(),
        ))
    }
    #[allow(refining_impl_trait)]
    async fn set_channels(&self, key: &str, channels: Vec<Channel>, total: i64) {
        let total_key = format!("{}:{}", key, "total");
        let channels_data: Vec<ChannelCatchingData> =
            channels.into_iter().map(Into::into).collect();
        let c: String = serde_json::to_string(&channels_data).unwrap_or_default();
        self.cache
            .insert(
                key.to_string(),
                CachedValue {
                    value: c,
                    ttl: None,
                },
            )
            .await;
        self.cache
            .insert(
                total_key,
                CachedValue {
                    value: total.to_string(),
                    ttl: None,
                },
            )
            .await;
    }
    async fn get_api_keys(
        &self,
        key: &str,
    ) -> Result<Vec<APIKey>, Box<dyn std::error::Error + Send + Sync>> {
        let val: Option<CachedValue> = self.cache.get(key).await;
        let Some(data) = val else {
            return Ok(vec![]);
        };
        let api_keys: Vec<APIKeyCatchingData> =
            serde_json::from_str(&data.value).unwrap_or_default();
        Ok(api_keys.into_iter().map(Into::into).collect())
    }
    #[allow(refining_impl_trait)]
    async fn set_api_keys(&self, key: &str, api_key: Vec<APIKey>) {
        let api_key_data: Vec<APIKeyCatchingData> = api_key.into_iter().map(Into::into).collect();
        let c: String = serde_json::to_string(&api_key_data).unwrap_or_default();
        self.cache
            .insert(
                key.to_string(),
                CachedValue {
                    value: c,
                    ttl: None,
                },
            )
            .await;
    }
    async fn get_api_key(
        &self,
        key: &str,
    ) -> Result<(Option<APIKey>, bool), Box<dyn std::error::Error + Send + Sync>> {
        let val = self.cache.get(key).await;
        let Some(data) = val else {
            return Ok((None, false));
        };
        if data.value == "-1" {
            return Ok((None, true));
        } else {
            let Some(api_key): Option<APIKeyCatchingData> = serde_json::from_str(&data.value)?
            else {
                return Ok((None, false));
            };
            return Ok((Some(api_key.into()), false));
        }
    }
    #[allow(refining_impl_trait)]
    async fn set_api_key(&self, key: &str, api_key: Option<APIKey>) {
        match api_key {
            None => {
                self.cache
                    .insert(
                        key.to_string(),
                        CachedValue {
                            value: "-1".to_string(),
                            ttl: Some(Duration::from_secs(180)),
                        },
                    )
                    .await;
            }
            Some(val) => {
                let api: APIKeyCatchingData = val.into();
                let data = serde_json::to_string(&api);
                if !data.is_err() {
                    self.cache
                        .insert(
                            key.to_string(),
                            CachedValue {
                                value: data.unwrap().to_string(),
                                ttl: Some(Duration::from_secs(180)),
                            },
                        )
                        .await;
                }
            }
        };
    }
}
