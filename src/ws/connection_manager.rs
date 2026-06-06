use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use tokio::sync::Mutex;
use tokio_tungstenite::tungstenite::Message;

use crate::ws::types::{ConnectionManager, Tx};

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            users: Arc::new(Mutex::new(HashMap::new())),
            rooms: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn add_user(&self, user_id: String, tx: Tx) {
        let mut users = self.users.lock().await;

        users.insert(user_id.clone(), tx);
        tracing::info!("user connected: {}", user_id);
    }

    pub async fn remove_user(&self, user_id: &str) {
        let mut users = self.users.lock().await;

        users.remove(user_id);
        let mut rooms = self.rooms.lock().await;
        for members in rooms.values_mut() {
            members.remove(user_id);
        }

        tracing::info!("user disconnected: {}", user_id);
    }

    pub async fn Join_room(&self, room_id: &str, user_id: &str) {
        let mut rooms = self.rooms.lock().await;
        rooms
            .entry(room_id.to_string())
            .or_insert_with(HashSet::new)
            .insert(user_id.to_string());

        tracing::info!("user {} joined room {}", user_id, room_id);
    }

    pub async fn leave_room(&self, room_id: &str, user_id: &str) {
        let mut rooms = self.rooms.lock().await;

        if let Some(members) = rooms.get_mut(room_id) {
            members.remove(user_id);

            if members.is_empty() {
                rooms.remove(room_id);
            }
        }
    }

    pub async fn room_members(&self, room_id: &str) -> Vec<String> {
        self.rooms
            .lock()
            .await
            .get(room_id)
            .map(|members| members.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub async fn send_to_user(&self, user_id: &str, message: Message) -> Result<(), String> {
        let users = self.users.lock().await;

        match users.get(user_id) {
            Some(tx) => tx.send(message).map_err(|e| format!("send failed: {e}")),
            None => Err(format!("user {} is not online", user_id)),
        }
    }

    pub async fn broadcast_to_room(&self, from: &str, room_id: &str, message: Message) {
        let members = self.room_members(room_id).await;
        let users = self.users.lock().await;

        for member_id in members {
            if member_id == from {
                continue;
            }

            if let Some(tx) = users.get(&member_id) {
                let _ = tx.send(message.clone());
            }
        }
    }

    pub async fn is_in_room(&self, room_id: &str, user_id: &str) -> bool {
        self.rooms
            .lock()
            .await
            .get(room_id)
            .map(|member| member.contains(user_id))
            .unwrap_or(false)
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
