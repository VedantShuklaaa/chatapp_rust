use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Serialize, Deserialize, Debug, FromRow)]
pub struct Messages {
	pub id: uuid::Uuid,
	pub receiver_id: uuid::Uuid,
	pub sender_id: uuid::Uuid,
	pub content: String,
	pub created_at: i64,
}

#[derive(Serialize, Deserialize, Debug, FromRow)]
pub struct PaginationParams {
	pub limit: Option<usize>,
	pub page: Option<usize>,
	pub sender_id: Option<String>,
	pub receiver_id: Option<String>, 
}