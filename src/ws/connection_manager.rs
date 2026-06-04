use std::{collections::HashMap, fmt::format, sync::Arc};

use tokio::sync::Mutex;
use tokio_tungstenite::tungstenite::Message;

use crate::ws::types::{ConnectionManager, Tx};

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            users: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn add_user(&self, user_id: String, tx: Tx) {
        let mut users = self.users.lock().await;

        users.insert(user_id.clone(), tx);
        println!("user added: {}", user_id);
    }

    pub async fn remove_user(&self, user_id: &str) {
        let mut users = self.users.lock().await;

        users.remove(user_id);
        println!("user removed: {}", user_id);
    }

    pub async fn send_to_user(&self, user_id: &str, message: Message) -> Result<(), String> {
        let users = self.users.lock().await;

        if let Some(tx) = users.get(user_id) {
            tx.send(message).map_err(|e| {
                tracing::error!(error = %e, "Failed to send message");
                format!("failed to send message: {e}")
            })?;

            Ok(())
        } else {
            Err(format!("user {} is not online", user_id))
        }
    }

    pub async fn is_online(&self, user_id: &str) -> bool {
        let users = self.users.lock().await;
        users.contains_key(user_id)
    }

	pub async fn online_count(&self) -> usize {
		let users = self.users.lock().await;
		users.len()
	}
}
