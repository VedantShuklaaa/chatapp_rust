use std::{collections::{HashMap, HashSet}, sync::Arc};
use tokio::sync::{Mutex, mpsc};
use tokio_tungstenite::tungstenite::Message;

pub type Tx = mpsc::UnboundedSender<Message>;
pub type User = Arc<Mutex<HashMap<String, Tx>>>;

#[derive(Clone)]
pub struct ConnectionManager {
    pub users: User,
    pub rooms: Arc<Mutex<HashMap<String, HashSet<String>>>>,
}
