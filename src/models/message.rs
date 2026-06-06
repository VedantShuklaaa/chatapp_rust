use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ClientMessage {
    Auth { token: String },
    // direct message (unchanged)
    Message { to: String, body: String },
    // room messages
    Join { room_id: String },
    Leave { room_id: String },
    Room { room_id: String, body: String },
}

#[derive(Debug, Serialize, Clone)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ServerMessage {
    // direct message
    Direct { from: String, body: String },
    // room message
    Room { room_id: String, from: String, body: String },
    // membership events — useful for showing "X joined" in the client
    Joined { room_id: String, user_id: String },
    Left { room_id: String, user_id: String },
    // errors
    Error { message: String },
}

impl ServerMessage {
    pub fn to_ws_message(&self) -> tokio_tungstenite::tungstenite::Message {
        let json = serde_json::to_string(self).unwrap();
        tokio_tungstenite::tungstenite::Message::Text(json.into())
    }
}
