use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::phc::SaltString,
};
use glue::errors::{NanoServiceError, NanoServiceErrorStatus};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewUser {
    pub email: String,
    pub password: String,
    pub unique_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct User {
    pub id: i32,
    pub email: String,
    pub password: String,
    pub unique_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TrimmedUser {
    pub id: i32,
    pub email: String,
    pub unique_id: String,
}

impl From<User> for TrimmedUser {
    fn from(user: User) -> Self {
        TrimmedUser {
            id: user.id,
            email: user.email,
            unique_id: user.unique_id,
        }
    }
}

impl NewUser {
    pub fn new(email: String, password: String) -> Result<NewUser, NanoServiceError> {
        let salt = SaltString::from_rng(&mut rand::rng());
        let argon2_hasher = Argon2::default();
        let hash = argon2_hasher
            .hash_password_with_salt(password.as_bytes(), salt.as_bytes())
            .map_err(|e| {
                NanoServiceError::new(
                    format!("Failed to hash password: {}", e),
                    NanoServiceErrorStatus::Unknown,
                )
            })?
            .to_string();

        let unique_id = Uuid::new_v4().to_string();

        Ok(NewUser {
            email,
            password: hash,
            unique_id,
        })
    }
}

impl User {
    pub fn verify_password(&self, password: String) -> Result<bool, NanoServiceError> {
        let argon2_hasher = Argon2::default();
        let parsed_hash = PasswordHash::new(&self.password).map_err(|e| {
            NanoServiceError::new(
                format!("Failed to parse password hash: {}", e),
                NanoServiceErrorStatus::Unknown,
            )
        })?;
        Ok(argon2_hasher
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }
}
