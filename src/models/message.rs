use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ClientMessage {
    Auth { token: String },
    Message { to: String, message: String },
}

#[derive(Debug, Serialize)]
pub struct ServerMessage {
    pub from: String,
    pub message: String,
}
