use std::str::FromStr;

use sqlx::{
    Connection, Error, Executor, PgConnection, Postgres, Transaction,
    postgres::{self, PgConnectOptions},
    query,
};

use crate::domain::channels::{
    models::user::{EmailAddress, FirstName, LastName, Password},
    ports::UserRepository,
};

pub struct PostgreSQL {
    conn: PgConnection,
}

impl PostgreSQL {
    pub async fn new(path: &str) -> Result<PostgreSQL, Error> {
        let opts = PgConnectOptions::from_str(path)?;
        let conn = PgConnection::connect_with(&opts).await?;
        Ok(PostgreSQL { conn })
    }

    pub async fn save_user(
        &self,
        tx: &mut Transaction<'_, postgres::Postgres>,
        first_name: FirstName,
        last_name: LastName,
        email: EmailAddress,
        password: Password,
    ) -> Result<u64, Error> {
        let first_name = first_name.to_string();
        let last_name = last_name.to_string();
        let email = email.to_string();
        let password = password.to_string();
        let q = query!(
            "INSERT INTO USERS(first_name, last_name, email, password) VALUES ($1, $2, $3, $4)",
            first_name,
            last_name,
            email,
            password
        );
        let result = tx.execute(q).await?;
        Ok(result.rows_affected())
    }
}
// impl UserRepository for Postgres {
//     async fn create_user(
//         &self,
//         user: crate::domain::channels::models::user::UserCreateRequest,
//     ) -> Result<crate::domain::channels::models::user::User, crate::domain::channels::models::user::CreateUserError>
//     {
//         let mut tx = self.conn.
//     }
// }
