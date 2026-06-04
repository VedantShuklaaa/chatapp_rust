use sqlx::PgPool;
use crate::ws::types::User;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub users: User,
}
