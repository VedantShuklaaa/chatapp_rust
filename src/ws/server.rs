use tokio::net::TcpListener;

use crate::ws::{handler::handle_socket, types::ConnectionManager};

pub async fn start_ws_server(addr: &str, manager: ConnectionManager) {
    let listener = TcpListener::bind(addr).await.unwrap();
    println!("ws server is currently running on: {}", addr);

    loop {
        let (stream, addr) = listener.accept().await.unwrap();
        tracing::info!("new user connected: {}", addr);

        let manager = manager.clone();
        tokio::spawn(async move { handle_socket(stream, manager).await });
    }
}
