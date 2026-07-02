use std::str::FromStr;

use chrono::{DateTime, Utc};
use sqlx::{
    Error, Executor, PgPool, Transaction,
    postgres::{self, PgConnectOptions},
    query,
};

use crate::domain::channels::{
    models::user::{
        self, AuthenticationTokenError, CreateUserError, CreateUserSessionError, EmailAddress,
        FirstName, GetUserError, LastName, Password, Session, SessionCreateRequest, Token, User,
        UserCreateRequest, Username, ViewUserDate,
    },
    ports::UserRepository,
};

#[derive(Clone)]
pub struct PostgreSQL {
    conn: PgPool,
}

impl PostgreSQL {
    pub async fn new(path: &str) -> Result<PostgreSQL, Error> {
        let opts = PgConnectOptions::from_str(path)?;
        let conn = PgPool::connect_with(opts).await?;
        Ok(PostgreSQL { conn })
    }

    pub async fn save_user(
        &self,
        tx: &mut Transaction<'_, postgres::Postgres>,
        first_name: FirstName,
        last_name: LastName,
        email: EmailAddress,
        password: Password,
        username: Username,
    ) -> Result<u64, Error> {
        let first_name = first_name.to_string();
        let last_name = last_name.to_string();
        let email = email.to_string();
        let password = password.to_string();
        let username = username.to_string();
        let q = query!(
            "INSERT INTO USERS(first_name, last_name, email, password, username) VALUES ($1, $2, $3, $4, $5)",
            first_name,
            last_name,
            email,
            password,
            username
        );
        let result = tx.execute(q).await?;
        Ok(result.rows_affected())
    }
    pub async fn save_session(
        &self,
        tx: &mut Transaction<'_, postgres::Postgres>,
        user_id: u64,
        session_token: Token,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<u64, Error> {
        let user_id = user_id as i32;
        let session_token = session_token.as_str().to_string();
        let created_at = created_at.naive_utc();
        let expired_at = expires_at.naive_utc();

        let q = query!(
            "INSERT INTO SESSIONS(user_id, session_token, created_at, expires_at) VALUES ($1, $2, $3, $4)",
            user_id,
            session_token,
            created_at,
            expired_at
        );
        let result = tx.execute(q).await?;
        Ok(result.rows_affected())
    }
}
impl UserRepository for PostgreSQL {
    async fn get_all_user(&self) -> Result<Vec<ViewUserDate>, GetUserError> {
        let rows: Vec<(String, String, String, String, i64)> =
            sqlx::query_as::<_, (String, String, String, String, i64)>(
                "SELECT first_name, last_name, email, username, id FROM users",
            )
            .fetch_all(&self.conn)
            .await
            .map_err(|err| GetUserError::Unknown(Box::new(err)))?;

        let users = rows
            .into_iter()
            .map(|(first_name, last_name, email, username, id)| {
                ViewUserDate::new(
                    email,
                    first_name,
                    last_name,
                    username,
                    id.try_into().unwrap(),
                )
            })
            .collect();

        Ok(users)
    }
    async fn create_user(
        &self,
        user: &UserCreateRequest,
        encrypted_password: Password,
    ) -> Result<User, CreateUserError> {
        let mut tx = self
            .conn
            .begin()
            .await
            .map_err(|err| CreateUserError::Unknown(Box::new(err)))?;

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
                        CreateUserError::DuplicatedUsername {
                            username: user.username().clone(),
                        }
                    } else if db_err.is_unique_violation() {
                        CreateUserError::DuplicatedEmail {
                            email: user.email().clone(),
                        }
                    } else {
                        CreateUserError::Unknown(Box::new(err))
                    }
                } else {
                    CreateUserError::Unknown(Box::new(err))
                }
            })?;

        tx.commit()
            .await
            .map_err(|err| CreateUserError::Unknown(Box::new(err)))?;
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
    ) -> Result<Session, CreateUserSessionError> {
        let mut tx = self
            .conn
            .begin()
            .await
            .map_err(|err| CreateUserSessionError::Unknown(Box::new(err)))?;

        let session_id = self
            .save_session(
                &mut tx,
                user_session.user_id.clone(),
                user_session.session_token.as_token(),
                user_session.created_at.clone(),
                user_session.expires_at.clone(),
            )
            .await
            .map_err(|err| {
                tracing::debug!("database error is {}", err);
                CreateUserSessionError::Unknown(Box::new(err))
            })?;

        tx.commit()
            .await
            .map_err(|err| CreateUserSessionError::Unknown(Box::new(err)))?;
        Ok(Session::new(user_session, session_id))
    }
    async fn get_session(&self, refresh_toke: &Token) -> Result<Session, AuthenticationTokenError> {
        let row: (String, DateTime<Utc>, DateTime<Utc>, i64, i64) =
            sqlx::query_as::<_, (String, DateTime<Utc>, DateTime<Utc>, i64, i64)>(
                "SELECT session_token, expires_at, created_at, user_id, id FROM users",
            )
            .fetch_one(&self.conn)
            .await
            .map_err(|err| AuthenticationTokenError::Unknown(Box::new(err)))?;
        let session = Session::new(
            &SessionCreateRequest::new(
                row.3.try_into().unwrap(),
                Token::new(&row.0)
                    .map_err(|err| AuthenticationTokenError::Unknown(Box::new(err)))?,
                row.2,
                row.1,
            ),
            row.4.try_into().unwrap(),
        );

        Ok(session)
    }
    async fn get_user_by_identifier(
        &self,
        username: Option<&Username>,
        email: Option<&EmailAddress>,
        password: &Password,
    ) -> Result<User, crate::domain::channels::models::user::AuthenticationTokenError> {
        todo!()
    }
}
