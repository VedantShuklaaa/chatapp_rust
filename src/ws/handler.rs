use futures_util::StreamExt;
use tokio::{net::TcpStream, sync::mpsc};
use tokio_tungstenite::accept_async;

use crate::{auth::middleware::authenticate_user, ws::types::ConnectionManager};

pub async fn handle_socket(stream: TcpStream, manager: ConnectionManager) {}
