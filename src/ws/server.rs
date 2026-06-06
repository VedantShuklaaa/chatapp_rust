use tokio::net::TcpListener;

use crate::{
    state::app_state::AppState,
    ws::{handler::handle_socket, types::ConnectionManager},
};

pub async fn start_ws_server(addr: &str, manager: ConnectionManager, state: AppState) {
    let listener = TcpListener::bind(addr).await.unwrap();
    println!("ws server is currently running on: {}", addr);

    loop {
        let (stream, addr) = listener.accept().await.unwrap();
        tracing::info!("new user connected: {}", addr);

        let manager = manager.clone();
        let jwt_secret = state.jwt_secret.clone();

        tokio::spawn(async move { handle_socket(&jwt_secret, stream, manager).await });
    }
}
