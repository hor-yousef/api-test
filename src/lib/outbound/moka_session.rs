use async_trait::async_trait;
use axum_session::{DatabaseError, DatabasePool};
use moka::future::Cache;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
struct SessionEntry {
    value: String,
    expires_at: i64,
}

#[derive(Clone, Debug)]
pub struct MokaSessionPool {
    cache: Cache<String, SessionEntry>,
}

impl MokaSessionPool {
    pub fn new(max_capacity: u64) -> Self {
        let cache = Cache::builder().max_capacity(max_capacity).build();

        Self { cache }
    }

    fn key(id: &str, table_name: &str) -> String {
        if table_name.is_empty() {
            id.to_owned()
        } else {
            format!("{table_name}:{id}")
        }
    }

    fn now() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64
    }

    fn is_expired(entry: &SessionEntry) -> bool {
        entry.expires_at <= Self::now()
    }
}

#[async_trait]
impl DatabasePool for MokaSessionPool {
    async fn initiate(&self, _table_name: &str) -> Result<(), DatabaseError> {
        // Moka does not require table initialization.
        Ok(())
    }

    async fn delete_by_expiry(&self, table_name: &str) -> Result<Vec<String>, DatabaseError> {
        let prefix = if table_name.is_empty() {
            None
        } else {
            Some(format!("{table_name}:"))
        };

        let now = Self::now();

        let expired_keys: Vec<String> = self
            .cache
            .iter()
            .filter_map(|(key, entry)| {
                let matches_table = prefix.as_ref().is_none_or(|prefix| key.starts_with(prefix));

                if matches_table && entry.expires_at <= now {
                    Some(key.as_ref().clone())
                } else {
                    None
                }
            })
            .collect();

        for key in &expired_keys {
            self.cache.invalidate(key).await;
        }

        Ok(expired_keys)
    }

    async fn count(&self, table_name: &str) -> Result<i64, DatabaseError> {
        let prefix = if table_name.is_empty() {
            None
        } else {
            Some(format!("{table_name}:"))
        };

        let now = Self::now();

        let count = self
            .cache
            .iter()
            .filter(|(key, entry)| {
                let matches_table = prefix.as_ref().is_none_or(|prefix| key.starts_with(prefix));

                matches_table && entry.expires_at > now
            })
            .count();

        Ok(count as i64)
    }

    async fn store(
        &self,
        id: &str,
        session: &str,
        expires: i64,
        table_name: &str,
    ) -> Result<(), DatabaseError> {
        let key = Self::key(id, table_name);

        // If the session is already expired, don't store it.
        if expires <= Self::now() {
            self.cache.invalidate(&key).await;
            return Ok(());
        }

        let entry = SessionEntry {
            value: session.to_owned(),
            expires_at: expires,
        };

        self.cache.insert(key, entry).await;

        Ok(())
    }

    async fn load(&self, id: &str, table_name: &str) -> Result<Option<String>, DatabaseError> {
        let key = Self::key(id, table_name);

        let Some(entry) = self.cache.get(&key).await else {
            return Ok(None);
        };

        if Self::is_expired(&entry) {
            self.cache.invalidate(&key).await;
            return Ok(None);
        }

        Ok(Some(entry.value.clone()))
    }

    async fn delete_one_by_id(&self, id: &str, table_name: &str) -> Result<(), DatabaseError> {
        let key = Self::key(id, table_name);

        self.cache.invalidate(&key).await;

        Ok(())
    }

    async fn exists(&self, id: &str, table_name: &str) -> Result<bool, DatabaseError> {
        let key = Self::key(id, table_name);

        let Some(entry) = self.cache.get(&key).await else {
            return Ok(false);
        };

        if Self::is_expired(&entry) {
            self.cache.invalidate(&key).await;
            return Ok(false);
        }

        Ok(true)
    }

    async fn delete_all(&self, table_name: &str) -> Result<(), DatabaseError> {
        if table_name.is_empty() {
            self.cache.invalidate_all();
            self.cache.run_pending_tasks().await;

            return Ok(());
        }

        let prefix = format!("{table_name}:");

        let keys: Vec<String> = self
            .cache
            .iter()
            .filter_map(|(key, _)| {
                if key.starts_with(&prefix) {
                    Some(key.as_ref().clone())
                } else {
                    None
                }
            })
            .collect();

        for key in keys {
            self.cache.invalidate(&key).await;
        }

        Ok(())
    }

    async fn get_ids(&self, table_name: &str) -> Result<Vec<String>, DatabaseError> {
        let prefix = if table_name.is_empty() {
            None
        } else {
            Some(format!("{table_name}:"))
        };

        let now = Self::now();

        Ok(self
            .cache
            .iter()
            .filter_map(|(key, entry)| {
                let matches_table = prefix.as_ref().is_none_or(|prefix| key.starts_with(prefix));

                if matches_table && entry.expires_at > now {
                    Some(key.as_ref().clone())
                } else {
                    None
                }
            })
            .collect())
    }

    fn auto_handles_expiry(&self) -> bool {
        true
    }
}
