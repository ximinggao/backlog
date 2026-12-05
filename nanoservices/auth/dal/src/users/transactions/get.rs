use std::num::FpCategory::Nan;

use glue::errors::{NanoServiceError, NanoServiceErrorStatus};

use crate::{
    connections::sqlx_postgres::SQLX_POSTGRES_POOL,
    users::{descriptors::SqlxPostgresDescriptor, schema::User},
};

pub trait GetByEmail {
    fn get_by_email(email: String) -> impl Future<Output = Result<User, NanoServiceError>> + Send;
}

pub trait GetByUniqueId {
    fn get_by_unique_id(
        unique_id: String,
    ) -> impl Future<Output = Result<User, NanoServiceError>> + Send;
}

impl GetByEmail for SqlxPostgresDescriptor {
    fn get_by_email(email: String) -> impl Future<Output = Result<User, NanoServiceError>> + Send {
        sqlx_postgres_get_by_email(email)
    }
}

impl GetByUniqueId for SqlxPostgresDescriptor {
    fn get_by_unique_id(id: String) -> impl Future<Output = Result<User, NanoServiceError>> + Send {
        sqlx_postgres_get_by_unique_id(id)
    }
}

async fn sqlx_postgres_get_by_unique_id(id: String) -> Result<User, NanoServiceError> {
    let item = sqlx::query_as::<_, User>("SELECT * FROM user WHERE unique_id = $1")
        .bind(id)
        .fetch_optional(&*SQLX_POSTGRES_POOL)
        .await
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    match item {
        None => Err(NanoServiceError::new(
            "User not found".to_string(),
            NanoServiceErrorStatus::NotFound,
        )),
        Some(user) => Ok(user),
    }
}

async fn sqlx_postgres_get_by_email(email: String) -> Result<User, NanoServiceError> {
    let item = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(&*SQLX_POSTGRES_POOL)
        .await
        .map_err(|e| NanoServiceError::new(e.to_string(), NanoServiceErrorStatus::Unknown))?;
    match item {
        None => Err(NanoServiceError::new(
            "User not found".to_string(),
            NanoServiceErrorStatus::NotFound,
        )),
        Some(user) => Ok(user),
    }
}
