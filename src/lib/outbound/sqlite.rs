use std::{path::Path, str::FromStr};

use chrono::{DateTime, Utc};
use sqlx::{
    Error, SqlitePool, Transaction, query, query_scalar,
    sqlite::{self, SqliteConnectOptions},
    types::Uuid,
};

use crate::domain::channels::{
    models::{
        channel::{
            Channel, ChannelErrorRequest, ChannelTitle, CreateChannelRequest, UpdateChannelRequest,
        },
        user::{
            APIKey, APIKeyError, APIKeyTitle, CreateAPIKeyRequest, EmailAddress, FirstName,
            GetSessionError, GetUserError, GetUserRequest, GetUsersError, LastName, Password,
            Session, SessionCreateRequest, Token, UpdateAPIKeyRequest, User, UserCreateRequest,
            UserError, UserSessionError, UserUpdateRequest, Username, ViewUserDate,
        },
    },
    ports::UserRepository,
};

#[derive(Clone)]
pub struct Sqlite {
    conn: SqlitePool,
}
#[derive(sqlx::FromRow)] // Add FromRow if you want to support manual decoding later
pub struct DBChannel {
    pub id: i64,
    pub title: String,
    pub disabled: Option<bool>, // Changed from bool to Option<bool>
    pub user_id: i64,
    pub required_auth: Option<bool>,
    pub total: Option<i64>,
}
#[derive(sqlx::FromRow)]
pub struct ViewUserDateDB {
    first_name: String,
    last_name: Option<String>,
    email: String,
    username: String,
    id: i64,
}
impl Sqlite {
    pub async fn new(path: &str) -> Result<Sqlite, Error> {
        tracing::info!("Connecting to Sqlite...");

        if Path::new(path).exists() {
            tracing::info!("SQLite database found: {}", path);
        } else {
            tracing::info!("SQLite database not found, creating: {}", path);
            std::fs::create_dir_all("./db")?;
        }
        let opts = SqliteConnectOptions::from_str(path)?
            .statement_cache_capacity(0)
            .create_if_missing(true);

        tracing::info!("PgConnectOptions parsed");

        let conn = SqlitePool::connect_with(opts).await?;
        sqlx::migrate!("./migrations/sqlite").run(&conn).await?;

        tracing::info!("Sqlite pool connected & migrate");

        Ok(Sqlite { conn })
    }

    pub async fn save_user(
        &self,
        tx: &mut Transaction<'_, sqlite::Sqlite>,
        first_name: FirstName,
        last_name: LastName,
        email: EmailAddress,
        password: Password,
        username: Username,
    ) -> Result<i64, Error> {
        let first_name = first_name.to_string();
        let last_name = last_name.to_string();
        let email = email.to_string();
        let password = password.to_string();
        let username = username.to_string();
        let q = query_scalar!(
            r#"
            INSERT INTO users (
                first_name,
                last_name,
                email,
                password,
                username
            )
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id as "id!: i64"
            "#,
            first_name,
            last_name,
            email,
            password,
            username
        );
        let result = q.fetch_one(&mut **tx).await?;
        Ok(result)
    }
    pub async fn save_channel(
        &self,
        tx: &mut Transaction<'_, sqlite::Sqlite>,
        title: &ChannelTitle,
        disabled: bool,
        user_id: i64,
    ) -> Result<i64, Error> {
        let title = title.to_string();
        let q = query_scalar!(
            r#"
            INSERT INTO CHANNEL(
                user_id,
                title,
                disabled
            )VALUES($1, $2, $3)
            RETURNING id as "id!: i64""#,
            user_id,
            title,
            disabled,
        )
        .fetch_one(&mut **tx)
        .await?;
        Ok(q)
    }
    pub async fn save_session(
        &self,
        tx: &mut Transaction<'_, sqlite::Sqlite>,
        user_id: i64,
        session_token: Token,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<i64, Error> {
        let user_id = user_id as i32;
        let session_token = session_token.as_str().to_string();
        let created_at = created_at.naive_utc();
        let expired_at = expires_at.naive_utc();

        let q = query!(
            r#"INSERT INTO SESSION(
                user_id,
                session_token,
                created_at,
                expires_at
            ) VALUES ($1, $2, $3, $4)
            RETURNING id as "id!: i64"
            "#,
            user_id,
            session_token,
            created_at,
            expired_at
        );
        let result = q.fetch_one(&mut **tx).await?;
        Ok(result.id.into())
    }
    pub async fn save_api_key(
        &self,
        tx: &mut Transaction<'_, sqlite::Sqlite>,
        user_id: i32,
        title: String,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<String, Error> {
        let expired_at = expires_at.naive_utc();
        let created = created_at.naive_utc();
        let i_uuid = Uuid::new_v4().to_string();
        let q = query_scalar!(
            r#"
            INSERT INTO api_key (
                id,
                title,
                user_id,
                expires_at,
                created_at
            )
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id as "id!: String"
            "#,
            i_uuid,
            title,
            user_id,
            expired_at,
            created
        )
        .fetch_one(&mut **tx)
        .await?;
        Ok(q.to_string())
    }
}
impl UserRepository for Sqlite {
    async fn get_all_user(&self, page: i64) -> Result<Vec<ViewUserDate>, GetUsersError> {
        let page = (page - 1) * 10;
        let rows: Vec<ViewUserDateDB> = sqlx::query_as!(
            ViewUserDateDB,
            r#"
            SELECT
                first_name,
                last_name,
                email,
                username,
                id as "id!: i64"
            FROM
                users
            order by id asc
            LIMIT 10 OFFSET $1
            "#,
            page,
        )
        .fetch_all(&self.conn)
        .await
        .map_err(|err| GetUsersError::Unknown(Box::new(err)))?;

        let users = rows
            .into_iter()
            .map(|db_data| {
                ViewUserDate::new(
                    db_data.email,
                    db_data.first_name,
                    db_data.last_name.unwrap_or("".to_string()).to_string(),
                    db_data.username,
                    db_data.id.try_into().unwrap(),
                )
            })
            .collect();

        Ok(users)
    }
    async fn create_user(
        &self,
        user: &UserCreateRequest,
        encrypted_password: Password,
    ) -> Result<User, UserError> {
        let mut tx = self
            .conn
            .begin()
            .await
            .map_err(|err| UserError::Unknown(Box::new(err)))?;

        let user_id = self
            .save_user(
                &mut tx,
                user.first_name().clone(),
                user.last_name().clone(),
                user.email().clone(),
                encrypted_password.clone(),
                user.username().clone(),
            )
            .await
            .map_err(|err| {
                if let Some(db_err) = err.as_database_error() {
                    tracing::debug!("database error is {}", db_err);
                    if db_err.constraint().unwrap_or("") == "users_username_key" {
                        UserError::DuplicatedUsername {
                            username: user.username().clone(),
                        }
                    } else if db_err.is_unique_violation() {
                        UserError::DuplicatedEmail {
                            email: user.email().clone(),
                        }
                    } else {
                        UserError::Unknown(Box::new(err))
                    }
                } else {
                    UserError::Unknown(Box::new(err))
                }
            })?;

        tx.commit()
            .await
            .map_err(|err| UserError::Unknown(Box::new(err)))?;
        Ok(User::new(
            &UserCreateRequest::new(
                user.email().clone(),
                encrypted_password.clone(),
                user.first_name().clone(),
                user.last_name().clone(),
                user.username().clone(),
            ),
            user_id,
        ))
    }
    async fn create_session(
        &self,
        user_session: &SessionCreateRequest,
        refresh_toke: &Token,
    ) -> Result<Session, UserSessionError> {
        let mut tx = self
            .conn
            .begin()
            .await
            .map_err(|err| UserSessionError::Unknown(Box::new(err)))?;

        let session_id = self
            .save_session(
                &mut tx,
                user_session.user_id.clone(),
                refresh_toke.clone(),
                user_session.created_at.clone(),
                user_session.expires_at.clone(),
            )
            .await
            .map_err(|err| {
                tracing::debug!("database error is {}", err);
                UserSessionError::Unknown(Box::new(err))
            })?;

        tx.commit()
            .await
            .map_err(|err| UserSessionError::Unknown(Box::new(err)))?;
        Ok(Session::new(
            user_session.user_id,
            refresh_toke.clone(),
            user_session.created_at,
            user_session.expires_at,
            session_id,
        ))
    }
    async fn get_active_session(&self, refresh_toke: &Token) -> Result<Session, GetSessionError> {
        let token = refresh_toke.as_str();
        match query!(
            r#"
            SELECT
                session_token,
                expires_at,
                created_at,
                user_id,
                id as "id!: i64"
            FROM
                session
            WHERE
                session_token = $1
                and expires_at > CURRENT_TIMESTAMP
            "#,
            token
        )
        .fetch_one(&self.conn)
        .await
        {
            Ok(row) => {
                let created_at = DateTime::from_naive_utc_and_offset(row.created_at.unwrap(), Utc);
                let expires_at = DateTime::from_naive_utc_and_offset(row.expires_at, Utc);
                let session = Session::new(
                    row.user_id.try_into().unwrap(),
                    Token::new(&row.session_token).unwrap(),
                    created_at,
                    expires_at,
                    row.id.try_into().unwrap(),
                );
                Ok(session)
            }
            Err(sqlx::Error::RowNotFound) => Err(GetSessionError::InvalidRefreshToken),
            Err(err) => Err(GetSessionError::Unknown(Box::new(err))),
        }
    }

    async fn create_channel(
        &self,
        channel_request: &CreateChannelRequest,
    ) -> Result<Channel, ChannelErrorRequest> {
        let mut tx = self.conn.begin().await.map_err(|err| {
            tracing::debug!("Has an error in create_channel while start tx {} ", err);
            ChannelErrorRequest::Unknown(Box::new(err))
        })?;

        let id = self
            .save_channel(
                &mut tx,
                &channel_request.title,
                channel_request.disabled,
                channel_request.user_id,
            )
            .await
            .map_err(|err| {
                if let Some(db_err) = err.as_database_error() {
                    if db_err.is_unique_violation() {
                        return ChannelErrorRequest::Duplicated;
                    }
                }
                tracing::debug!(
                    "Has an error in create_channel while using save channel {} ",
                    err
                );
                ChannelErrorRequest::Unknown(Box::new(err))
            })?;
        tx.commit()
            .await
            .map_err(|err| ChannelErrorRequest::Unknown(Box::new(err)))?;
        Ok(Channel::new_from_request(&channel_request, id))
    }
    async fn get_user_by_identifier(
        &self,
        login_request: &GetUserRequest,
    ) -> Result<ViewUserDate, GetUserError> {
        tracing::debug!("database para request is {:?}", login_request);
        let email = login_request.email_or_username().clone();
        let password = login_request.password().clone().to_string();
        query!(
            r#"
                SELECT
                    username,
                    email,
                    password,
                    first_name,
                    last_name,
                    id as "id!: i64"
                FROM
                    users
                where
                    (email = $1 or username = $1)
                    and password = $2
            "#,
            email,
            password
        )
        .fetch_one(&self.conn)
        .await
        .map_err(|_| GetUserError::InvalidIdentity)
        .and_then(|value| {
            Ok(ViewUserDate::new(
                value.email,
                value.first_name,
                value.last_name.unwrap_or("".to_string()).to_string(),
                value.username,
                value.id.try_into().unwrap(),
            ))
        })
    }

    async fn get_all_channel(
        &self,
        page: i64,
        user_id: i64,
    ) -> Result<(Vec<Channel>, i64), ChannelErrorRequest> {
        let page = (page - 1) * 10;
        let rows: Vec<DBChannel> = sqlx::query_as!(
            DBChannel,
            r#"SELECT
                    id as "id!: i64",
                    title,
                    disabled AS "disabled: bool",
                    user_id,
                    required_auth,
                    total.c as total
                FROM
                    channel
                cross join (
                    select count(1) as c
                    from channel
                    where
                        user_id = $1
                ) total
                where
                    user_id = $1
                order by id asc
                LIMIT 10 OFFSET $2
            "#,
            user_id,
            page,
        )
        .fetch_all(&self.conn)
        .await
        .map_err(|err| ChannelErrorRequest::Unknown(Box::new(err)))?;
        let total = rows.first().and_then(|channel| channel.total).unwrap_or(0);
        let channel = rows
            .into_iter()
            .map(|channel| {
                Channel::new(
                    ChannelTitle::new(channel.title).unwrap(),
                    channel.disabled.unwrap_or_default(),
                    channel.user_id,
                    channel.id,
                    channel.required_auth.unwrap_or_default(),
                )
            })
            .collect();
        Ok((channel, total))
    }
    async fn get_all_no_pagination(&self) -> Result<Vec<Channel>, ChannelErrorRequest> {
        let rows: Vec<DBChannel> = sqlx::query_as!(
            DBChannel,
            r#"
            SELECT
                id as "id!: i64",
                title,
                disabled AS "disabled: bool",
                user_id,
                required_auth,
                0 as "total!: i64"
            FROM
                channel"#
        )
        .fetch_all(&self.conn)
        .await
        .map_err(|err| ChannelErrorRequest::Unknown(Box::new(err)))?;
        let channel = rows
            .into_iter()
            .map(|channel| {
                Channel::new(
                    ChannelTitle::new(channel.title).unwrap(),
                    channel.disabled.unwrap_or_default(),
                    channel.user_id,
                    channel.id,
                    channel.required_auth.unwrap_or_default(),
                )
            })
            .collect();
        Ok(channel)
    }
    async fn get_channel_total(&self) -> Result<i64, ChannelErrorRequest> {
        let result = query!(r#"select count(1) as "channel_count!:i64" from channel"#)
            .fetch_one(&self.conn)
            .await
            .map_err(|err| ChannelErrorRequest::Unknown(Box::new(err)))?;
        Ok(result.channel_count)
    }
    async fn get_user_total(&self) -> Result<i64, GetUsersError> {
        let result = query!(r#"select count(1) as "user_count!:i64" from users"#)
            .fetch_one(&self.conn)
            .await
            .map_err(|err| GetUsersError::Unknown(Box::new(err)))?;
        Ok(result.user_count)
    }
    async fn create_api_key(
        &self,
        api_key_request: &CreateAPIKeyRequest,
    ) -> Result<APIKey, APIKeyError> {
        let mut tx = self.conn.begin().await.map_err(|err| {
            tracing::debug!(
                "Has an error in create_api_key while start transaction {} ",
                err
            );
            APIKeyError::Unknown(Box::new(err))
        })?;
        let result = self
            .save_api_key(
                &mut tx,
                api_key_request.user_id.try_into().unwrap(),
                api_key_request.title.to_string(),
                api_key_request.created_at,
                api_key_request.expires_at,
            )
            .await
            .map_err(|err| {
                tracing::debug!(
                    "Has an error in create_api_key while start transaction {} ",
                    err
                );
                APIKeyError::Unknown(Box::new(err))
            })?;
        tx.commit()
            .await
            .map_err(|err| APIKeyError::Unknown(Box::new(err)))?;
        Ok(APIKey::new(
            api_key_request.user_id,
            api_key_request.title.clone(),
            api_key_request.created_at,
            api_key_request.expires_at,
            api_key_request.disabled,
            result,
        ))
    }
    async fn get_all_user_session(
        &self,
        page: i64,
        user_id: i32,
    ) -> Result<(Vec<Session>, u32), GetSessionError> {
        let page = (page - 1) * 10;
        let data = query!(
            r#"
            Select
                id as "id!: i64",
                user_id,
                session_token,
                created_at,
                expires_at,
                COUNT(1) OVER () as "c!: i64"
            from
                session
            where
                user_id = $1
            order by id asc
            LIMIT 10 OFFSET $2
            "#,
            user_id,
            page,
        )
        .fetch_all(&self.conn)
        .await
        .map_err(|err| GetSessionError::Unknown(Box::new(err)))?;
        // Extract total count from first row if available, fallback to 0 if page is out of bounds/empty
        let total_count = data.first().unwrap().c;

        let sessions = data
            .into_iter()
            .map(|d| {
                let token = Token::new(&d.session_token)
                    .map_err(|err| GetSessionError::Unknown(Box::new(err)))?;

                let created_at = d
                    .created_at
                    .unwrap_or_else(|| Utc::now().naive_utc())
                    .and_utc();
                let expires_at = d.expires_at.and_utc();

                Ok(Session::new(
                    d.user_id.into(),
                    token,
                    created_at,
                    expires_at,
                    d.id.into(),
                ))
            })
            .collect::<Result<Vec<Session>, GetSessionError>>()?;

        Ok((sessions, total_count.try_into().unwrap()))
    }
    async fn get_user_active_session(
        &self,
        user_id: i32,
    ) -> Result<(Vec<Session>, u32), GetSessionError> {
        let data = query!(
            r#"
            Select
                id as "id!: i64",
                user_id,
                session_token,
                created_at,
                expires_at,
                COUNT(1) OVER () as "c!: i64"
            from
                session
            where
                user_id = $1
                and expires_at > CURRENT_TIMESTAMP
            order by id asc
            "#,
            user_id,
        )
        .fetch_all(&self.conn)
        .await
        .map_err(|err| GetSessionError::Unknown(Box::new(err)))?;

        // Extract total count from first row if available, fallback to 0 if page is out of bounds/empty
        let total_count = data.first().map(|d| d.c).unwrap_or_default();

        let sessions = data
            .into_iter()
            .map(|d| {
                let token = Token::new(&d.session_token)
                    .map_err(|err| GetSessionError::Unknown(Box::new(err)))?;

                let created_at = d
                    .created_at
                    .unwrap_or_else(|| Utc::now().naive_utc())
                    .and_utc();
                let expires_at = d.expires_at.and_utc();

                Ok(Session::new(
                    d.user_id.into(),
                    token,
                    created_at,
                    expires_at,
                    d.id.into(),
                ))
            })
            .collect::<Result<Vec<Session>, GetSessionError>>()?;

        Ok((sessions, total_count.try_into().unwrap()))
    }
    async fn get_user_by_id(&self, user_id: i64) -> Result<ViewUserDate, GetUserError> {
        match query!(
            r#"
            SELECT
                first_name,
                last_name,
                email,
                username,
                id as "id!: i64"
            FROM users
            WHERE id = $1
            "#,
            user_id
        )
        .fetch_one(&self.conn)
        .await
        {
            Ok(user) => Ok(ViewUserDate::new(
                user.email,
                user.first_name,
                user.last_name.unwrap_or("".to_string()).to_string(),
                user.username,
                user.id.try_into().unwrap(),
            )),
            Err(sqlx::Error::RowNotFound) => Err(GetUserError::InvalidIdentity),
            Err(err) => Err(GetUserError::Unknown(Box::new(err))),
        }
    }
    async fn get_channel_by_id(&self, channel_id: i64) -> Result<Channel, ChannelErrorRequest> {
        match query!(
            r#"
            SELECT
                id as "id!: i64",
                title,
                disabled AS "disabled: bool",
                user_id,
                required_auth
            FROM channel
            WHERE id = $1
            "#,
            channel_id
        )
        .fetch_one(&self.conn)
        .await
        {
            Ok(channel) => Ok(Channel::new(
                ChannelTitle::new(channel.title).unwrap(),
                channel.disabled.unwrap_or_default(),
                channel.user_id,
                channel.id,
                channel.required_auth,
            )),
            Err(sqlx::Error::RowNotFound) => Err(ChannelErrorRequest::NotFound),
            Err(err) => Err(ChannelErrorRequest::Unknown(Box::new(err))),
        }
    }
    async fn get_api_keys(
        &self,
        page: i64,
        user_id: i32,
    ) -> Result<(Vec<APIKey>, i64), APIKeyError> {
        let page = (page - 1) * 10;
        let res = query!(
            r#"
            SELECT
                id as "id!: String",
                title,
                user_id,
                expires_at,
                created_at,
                disabled,
                COUNT(1) OVER () as "total!: i64"
            FROM
                api_key
            where
                user_id = $1
            order by id asc
            LIMIT 10 OFFSET $2
            "#,
            user_id,
            page
        )
        .fetch_all(&self.conn)
        .await;
        match res {
            Err(sqlx::Error::RowNotFound) => Err(APIKeyError::NotFound),
            Ok(data) => {
                let coll = data
                    .iter()
                    .map(|d| {
                        let title = APIKeyTitle::new(&d.title).unwrap();
                        let created_at =
                            DateTime::from_naive_utc_and_offset(d.created_at.unwrap(), Utc);
                        let expires_at = DateTime::from_naive_utc_and_offset(d.expires_at, Utc);
                        APIKey::new(
                            d.user_id.into(),
                            title,
                            created_at,
                            expires_at,
                            d.disabled.unwrap_or_default(),
                            d.id.to_string(),
                        )
                    })
                    .collect();
                let total = data.first().map(|d| d.total).unwrap_or_default();

                return Ok((coll, total));
            }
            Err(err) => {
                tracing::error!("{:?}", err);
                Err(APIKeyError::Unknown(Box::new(err)))
            }
        }
    }
    async fn get_user_api_key_by_id(
        &self,
        id: String,
        user_id: i32,
    ) -> Result<APIKey, APIKeyError> {
        let res = query!(
            r#"
            SELECT
                id as "id!: String",
                title,
                user_id,
                expires_at,
                created_at,
                disabled
            FROM
                api_key
            WHERE
                id = $1
                and user_id = $2
            "#,
            id,
            user_id,
        )
        .fetch_one(&self.conn)
        .await;
        match res {
            Err(sqlx::Error::RowNotFound) => Err(APIKeyError::NotFound),
            Ok(d) => {
                let title = APIKeyTitle::new(&d.title).unwrap();
                let created_at = DateTime::from_naive_utc_and_offset(d.created_at.unwrap(), Utc);
                let expires_at = DateTime::from_naive_utc_and_offset(d.expires_at, Utc);
                return Ok(APIKey::new(
                    d.user_id.into(),
                    title,
                    created_at,
                    expires_at,
                    d.disabled.unwrap_or_default(),
                    d.id.to_string(),
                ));
            }
            Err(err) => {
                tracing::error!("{:?}", err);
                Err(APIKeyError::Unknown(Box::new(err)))
            }
        }
    }
    async fn get_valid_api_key_by_id(&self, id: Uuid) -> Result<APIKey, APIKeyError> {
        let res = query!(
            r#"
            SELECT
                id as "id!: i64",
                title,
                user_id,
                expires_at,
                created_at,
                disabled
            FROM
                api_key
            WHERE
                id = $1
                and expires_at > CURRENT_TIMESTAMP
            "#,
            id,
        )
        .fetch_one(&self.conn)
        .await;
        match res {
            Err(sqlx::Error::RowNotFound) => Err(APIKeyError::NotFound),
            Ok(d) => {
                let title = APIKeyTitle::new(&d.title).unwrap();
                let created_at = DateTime::from_naive_utc_and_offset(d.created_at.unwrap(), Utc);
                let expires_at = DateTime::from_naive_utc_and_offset(d.expires_at, Utc);
                return Ok(APIKey::new(
                    d.user_id.into(),
                    title,
                    created_at,
                    expires_at,
                    d.disabled.unwrap_or_default(),
                    d.id.to_string(),
                ));
            }
            Err(err) => {
                tracing::error!("{:?}", err);
                Err(APIKeyError::Unknown(Box::new(err)))
            }
        }
    }
    async fn delete_channel_by_id(
        &self,
        id: i64,
        user_id: i64,
    ) -> Result<bool, ChannelErrorRequest> {
        let q = query_scalar!(
            "
            delete from channel where id = $1 and user_id = $2
            ",
            id,
            user_id
        )
        .execute(&self.conn)
        .await;
        match q {
            Ok(d) => {
                if d.rows_affected() == 0 {
                    return Err(ChannelErrorRequest::NotFound);
                }
                Ok(true)
            }
            Err(err) => Err(ChannelErrorRequest::Unknown(Box::new(err))),
        }
    }
    async fn update_channel_by_id(
        &self,
        id: i64,
        request: UpdateChannelRequest,
    ) -> Result<Channel, ChannelErrorRequest> {
        let title = match request.title {
            Some(v) => Some(v.to_string()),
            None => None,
        };
        let disabled = request.disabled.unwrap_or(false);
        let required_auth = request.required_auth.unwrap_or(false);
        let q = query!(
            r#"
             UPDATE channel
             SET
                 title = COALESCE($2, title),
                 disabled = $3,
                 required_auth = $4
             WHERE id = $1
             RETURNING
                 id as "id!: i64",
                 title,
                 disabled,
                 required_auth,
                 user_id
             "#,
            id,
            title,
            disabled,
            required_auth,
        )
        .fetch_one(&self.conn)
        .await;
        match q {
            Ok(channel) => Ok(Channel::new(
                ChannelTitle::new(channel.title).unwrap(),
                channel.disabled.unwrap_or_default(),
                channel.user_id,
                channel.id,
                channel.required_auth,
            )),
            Err(err) => Err(ChannelErrorRequest::Unknown(Box::new(err))),
        }
    }
    async fn update_api_key_by_id(
        &self,
        id: String,
        request: UpdateAPIKeyRequest,
    ) -> Result<String, APIKeyError> {
        let title = match request.title() {
            Some(v) => Some(v.to_string()),
            None => None,
        };
        let disabled = request.disabled().clone();
        let expires_at = request.expires_at().map(|dt| dt.naive_utc());
        let disabled = disabled.unwrap_or(false);
        let q = query_scalar!(
            r#"
            update api_key
            set
                title = COALESCE($2, title),
                disabled = $3,
                expires_at = COALESCE($4, expires_at)
            where id = $1
            RETURNING id as "id!: String"
            "#,
            id,
            title,
            disabled,
            expires_at,
        )
        .fetch_one(&self.conn)
        .await;

        match q {
            Ok(d) => Ok(d),
            Err(err) => {
                tracing::error!("{:?}", err);
                Err(APIKeyError::Unknown(Box::new(err)))
            }
        }
    }
    async fn delete_user_by_id(&self, id: i64) -> Result<bool, UserError> {
        let q = query_scalar!(
            "
            delete from users where id = $1
            ",
            id,
        )
        .execute(&self.conn)
        .await;
        match q {
            Ok(_) => Ok(true),
            Err(err) => Err(UserError::Unknown(Box::new(err))),
        }
    }
    async fn update_user_by_id(
        &self,
        id: i64,
        request: UserUpdateRequest,
    ) -> Result<i64, UserError> {
        let last_name = request.last_name().to_string();
        let first_name = request.first_name().to_string();
        let q = query_scalar!(
            r#"
            update users
            set
                first_name = COALESCE($2, first_name),
                last_name = COALESCE($3, last_name)
            where id = $1
            returning id as "id!: i64"
            "#,
            id,
            first_name,
            last_name
        )
        .fetch_one(&self.conn)
        .await;
        match q {
            Ok(d) => Ok(d),
            Err(err) => Err(UserError::Unknown(Box::new(err))),
        }
    }
    async fn end_user_session(
        &self,
        user_id: i32,
        session_id: i32,
    ) -> Result<i32, UserSessionError> {
        let q = query_scalar!(
            r#"
            update session
            set
                expires_at = CURRENT_TIMESTAMP
            where
                id = $1
                and
                    user_id = $2
            returning id as "id!: i32"
            "#,
            session_id,
            user_id
        )
        .fetch_one(&self.conn)
        .await;
        match q {
            Ok(d) => Ok(d),
            Err(err) => Err(UserSessionError::Unknown(Box::new(err))),
        }
    }
}
