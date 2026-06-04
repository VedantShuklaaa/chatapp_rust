use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ClientMessage {
	pub to: String, 
	pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ServerMessage {
	pub from: String,
	pub message: String,
}