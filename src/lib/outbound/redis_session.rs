use async_trait::async_trait;
use axum_session::{DatabaseError, DatabasePool};
use redis::{AsyncConnectionConfig, Client, aio::MultiplexedConnection};
use std::time::Duration;

#[derive(Clone)]
pub struct RedisSessionPool {
    client: Client,
    config: AsyncConnectionConfig,
}

impl RedisSessionPool {
    pub fn new(client: Client) -> Self {
        let config = AsyncConnectionConfig::new()
            .set_connection_timeout(Some(Duration::from_secs(5)))
            .set_response_timeout(Some(Duration::from_secs(5)));

        Self { client, config }
    }

    async fn connection(&self) -> Result<MultiplexedConnection, DatabaseError> {
        self.client
            .get_multiplexed_async_connection_with_config(&self.config)
            .await
            .map_err(|err| DatabaseError::GenericAcquire(err.to_string()))
    }
}

#[async_trait]
impl DatabasePool for RedisSessionPool {
    async fn initiate(&self, _table_name: &str) -> Result<(), DatabaseError> {
        // Redis does not use tables.
        Ok(())
    }

    async fn delete_by_expiry(&self, _table_name: &str) -> Result<Vec<String>, DatabaseError> {
        // Redis handles expiration automatically with EXPIRE/EXPIREAT.
        Ok(Vec::new())
    }

    async fn count(&self, table_name: &str) -> Result<i64, DatabaseError> {
        let mut con = self.connection().await?;

        if table_name.is_empty() {
            redis::cmd("DBSIZE")
                .query_async(&mut con)
                .await
                .map_err(|err| DatabaseError::GenericSelectError(err.to_string()))
        } else {
            let keys: Vec<String> = scan_keys(&mut con, &format!("{table_name}:*")).await?;

            Ok(keys.len() as i64)
        }
    }

    async fn store(
        &self,
        id: &str,
        session: &str,
        expires: i64,
        table_name: &str,
    ) -> Result<(), DatabaseError> {
        let id = if table_name.is_empty() {
            id.to_owned()
        } else {
            format!("{table_name}:{id}")
        };

        let mut con = self.connection().await?;

        redis::pipe()
            .atomic()
            .set(&id, session)
            .ignore()
            .expire_at(&id, expires)
            .ignore()
            .query_async::<()>(&mut con)
            .await
            .map_err(|err| DatabaseError::GenericInsertError(err.to_string()))?;

        Ok(())
    }

    async fn load(&self, id: &str, table_name: &str) -> Result<Option<String>, DatabaseError> {
        let id = if table_name.is_empty() {
            id.to_owned()
        } else {
            format!("{table_name}:{id}")
        };

        let mut con = self.connection().await?;

        redis::cmd("GET")
            .arg(id)
            .query_async(&mut con)
            .await
            .map_err(|err| DatabaseError::GenericSelectError(err.to_string()))
    }

    async fn delete_one_by_id(&self, id: &str, table_name: &str) -> Result<(), DatabaseError> {
        let id = if table_name.is_empty() {
            id.to_owned()
        } else {
            format!("{table_name}:{id}")
        };

        let mut con = self.connection().await?;

        redis::cmd("DEL")
            .arg(id)
            .query_async::<()>(&mut con)
            .await
            .map_err(|err| DatabaseError::GenericDeleteError(err.to_string()))?;

        Ok(())
    }

    async fn exists(&self, id: &str, table_name: &str) -> Result<bool, DatabaseError> {
        let id = if table_name.is_empty() {
            id.to_owned()
        } else {
            format!("{table_name}:{id}")
        };

        let mut con = self.connection().await?;

        redis::cmd("EXISTS")
            .arg(id)
            .query_async(&mut con)
            .await
            .map_err(|err| DatabaseError::GenericSelectError(err.to_string()))
    }

    async fn delete_all(&self, table_name: &str) -> Result<(), DatabaseError> {
        let mut con = self.connection().await?;

        if table_name.is_empty() {
            redis::cmd("FLUSHDB")
                .query_async::<()>(&mut con)
                .await
                .map_err(|err| DatabaseError::GenericDeleteError(err.to_string()))?;
        } else {
            let keys = scan_keys(&mut con, &format!("{table_name}:*")).await?;

            for key in keys {
                redis::cmd("DEL")
                    .arg(key)
                    .query_async::<()>(&mut con)
                    .await
                    .map_err(|err| DatabaseError::GenericDeleteError(err.to_string()))?;
            }
        }

        Ok(())
    }

    async fn get_ids(&self, table_name: &str) -> Result<Vec<String>, DatabaseError> {
        let mut con = self.connection().await?;

        let pattern = if table_name.is_empty() {
            "*".to_owned()
        } else {
            format!("{table_name}:*")
        };

        scan_keys(&mut con, &pattern).await
    }

    fn auto_handles_expiry(&self) -> bool {
        true
    }
}

async fn scan_keys(
    con: &mut MultiplexedConnection,
    pattern: &str,
) -> Result<Vec<String>, DatabaseError> {
    let mut cursor: u64 = 0;
    let mut keys = Vec::new();

    loop {
        let (next_cursor, batch): (u64, Vec<String>) = redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg(pattern)
            .arg("COUNT")
            .arg(100)
            .query_async(con)
            .await
            .map_err(|err| DatabaseError::GenericSelectError(err.to_string()))?;

        keys.extend(batch);
        cursor = next_cursor;

        if cursor == 0 {
            break;
        }
    }

    Ok(keys)
}
