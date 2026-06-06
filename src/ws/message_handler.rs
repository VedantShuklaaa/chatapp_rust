use tokio_tungstenite::tungstenite::Message;

use crate::{
    models::message::{ClientMessage, ServerMessage},
    ws::types::ConnectionManager,
};

pub async fn handle_message(msg: Message, from: &str, manager: &ConnectionManager) {
    let text = match msg {
        Message::Text(text) => text,
        _ => return,
    };

    let parsed: ClientMessage = match serde_json::from_str(&text) {
        Ok(m) => m,
        Err(e) => {
            tracing::warn!(error = %e, "bad message from {}", from);
            let _ = manager
                .send_to_user(
                    from,
                    ServerMessage::Error {
                        message: "invalid message format".to_string(),
                    }
                    .to_ws_message(),
                )
                .await;
            return;
        }
    };

    match parsed {
        ClientMessage::Auth { .. } => {
            tracing::warn!("unexpected auth message from {}", from);
        }

        ClientMessage::Message { to, body } => {
            let msg = ServerMessage::Direct {
                from: from.to_string(),
                body,
            }
            .to_ws_message();

            if let Err(e) = manager.send_to_user(&to, msg).await {
                tracing::warn!("{}", e);
            }
        }

        ClientMessage::Join { room_id } => {
            manager.Join_room(&room_id, from).await;

            let event = ServerMessage::Joined {
                room_id: room_id.clone(),
                user_id: from.to_string(),
            }
            .to_ws_message();
            manager.broadcast_to_room(&room_id, from, event).await;
        }

        ClientMessage::Leave { room_id } => {
            manager.leave_room(&room_id, from).await;

            let event = ServerMessage::Left {
                room_id: room_id.clone(),
                user_id: from.to_string(),
            }
            .to_ws_message();
            manager.broadcast_to_room(&room_id, from, event).await;
        }

        ClientMessage::Room { room_id, body } => {
            if !manager.is_in_room(&room_id, from).await {
                let _ = manager
                    .send_to_user(
                        from,
                        ServerMessage::Error {
                            message: format!("you are not in room {}", room_id),
                        }
                        .to_ws_message(),
                    )
                    .await;
                return;
            }

            let msg = ServerMessage::Room {
                room_id: room_id.clone(),
                from: from.to_string(),
                body,
            }
            .to_ws_message();

            manager.broadcast_to_room(&room_id, from, msg).await;
        }
    }
}
