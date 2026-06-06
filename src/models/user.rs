use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Serialize, Deserialize, FromRow, Clone, Debug)]
pub struct AuthUser {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize, FromRow, Clone, Debug)]
pub struct User {
    pub id: uuid::Uuid,
    pub username: String,
    pub password: String,
    pub created_at: i64,
}
