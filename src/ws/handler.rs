use futures_util::{SinkExt, StreamExt};
use tokio::{net::TcpStream, sync::mpsc};
use tokio_tungstenite::{accept_async, tungstenite::Message};

use crate::{
    auth::middleware::authenticate_user,
    ws::{message_handler::handle_message, types::ConnectionManager},
};

pub async fn handle_socket(secret: &str, stream: TcpStream, manager: ConnectionManager) {
    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            tracing::error!(error = %e, "ws handshake failed");
            return;
        }
    };

    let (mut sender, mut receiver) = ws_stream.split();

    let user_id = match authenticate_user(&mut receiver, secret).await {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, "auth failed: {}", e);
            let _ = sender.send(Message::Text("Unauthorized".into())).await;
            return;
        }
    };

    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();

    manager.add_user(user_id.clone(), tx).await;
    let _ = sender.send(Message::Text("Authenticated".into())).await;

    let mut send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    let manager_clone = manager.clone();
    let user_id_clone = user_id.clone();

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(_) => {
                    handle_message(msg, &user_id_clone, &manager_clone).await;
                }

                Message::Close(_) => {
                    break;
                }

                _ => {}
            }
        }
    });

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    manager.remove_user(&user_id).await;
    tracing::info!("user disconnected {}", user_id);
}
