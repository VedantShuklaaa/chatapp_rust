use std::sync::Arc;

use crate::{repositories::user_repository::UserRepository, ws::types::User};
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub users: User,
    pub jwt_secret: Arc<String>,
    pub user_repo: Arc<dyn UserRepository>,
}
