use tokio_tungstenite::tungstenite::Message;

use crate::{
    models::message::{ClientMessage, ServerMessage},
    ws::types::ConnectionManager,
};

pub async fn handle_private_message(msg: Message, from: &str, manager: &ConnectionManager) {
    let text = match msg {
        Message::Text(text) => text,
        _ => return,
    };

    let parsed: ClientMessage = match serde_json::from_str(&text) {
        Ok(m) => m,
        Err(e) => {
            tracing::warn!(error = %e, "bad message from {}", from);
            return;
        }
    };

    match parsed {
        ClientMessage::Message { to, message } => {
            let server_msg = ServerMessage {
                from: from.to_string(),
                message,
            };
            let payload = serde_json::to_string(&server_msg).unwrap();
            match manager.send_to_user(&to, Message::Text(payload.into())).await {
                Ok(_) => {}
                Err(e) => tracing::warn!("{}", e),
            }
        }
        ClientMessage::Auth { .. } => {
            // ignore auth messages after initial handshake
            tracing::warn!("unexpected auth message from {}", from);
        }
    }
}
