use sqlx::PgPool;

use crate::models::user::{User};

#[derive(Debug, thiserror::Error)]
pub enum UserRepoError {
    #[error("user not found")]
    NotFound,

    #[error("username already taken")]
    AlreadyExists,

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_username(&self, username: &str) -> Result<User, UserRepoError>;
    async fn create(&self, username: &str, hashed: &str) -> Result<User, UserRepoError>;
    async fn find_by_id(&self, id: uuid::Uuid) -> Result<User, UserRepoError>;
}

#[async_trait::async_trait]
impl UserRepository for PgUserRepository {
    async fn find_by_username(&self, username: &str) -> Result<User, UserRepoError> {
        sqlx::query_as::<_, User>(
            r#"
			SELECT id, username, password, created_at
			FROM users
			WHERE username = $1
			"#,
        )
        .bind(username)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => UserRepoError::NotFound,
            other => UserRepoError::Database(other),
        })
    }

    #[allow(clippy::collapsible_if)]
    async fn create(&self, username: &str, hashed: &str) -> Result<User, UserRepoError> {
        sqlx::query_as::<_, User>(
            r#"
			INSERT INTO users (username, password)
			VALUES ($1, $2)
			RETURNING id, username, password, created_at
			"#,
        )
        .bind(username)
        .bind(hashed)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if let sqlx::Error::Database(ref db_err) = e {
                if db_err.code().as_deref() == Some("23505") {
                    return UserRepoError::AlreadyExists;
                }
            }
            UserRepoError::Database(e)
        })
    }

    async fn find_by_id(&self, id: uuid::Uuid) -> Result<User, UserRepoError> {
        sqlx::query_as::<_, User>(
            r#"
			SELECT id, username, password, created_at
			FROM users
			WHERE id = $1
			"#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => UserRepoError::NotFound,
            other => UserRepoError::Database(other),
        })
    }
}
