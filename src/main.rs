mod auth;
mod config;
mod db;
mod handlers;
mod models;
mod routes;
mod state;
mod ws;

use std::{collections::HashMap, sync::Arc};

use axum::{Router, serve};
use tokio::{net::TcpListener, sync::Mutex};

use crate::{
    config::config::{HTTP_HOST, HTTP_PORT, WS_HOST, WS_PORT},
    db::connection::connect_db,
    routes::auth_route::auth_route,
    state::app_state::AppState, ws::{server::start_ws_server, types::{ConnectionManager, User}},
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();
    let db = connect_db().await;
    let users: User = Arc::new(Mutex::new(HashMap::new()));

    let state = AppState { db, users};

    let manager = ConnectionManager::new();

    let ws_addr = format!("{}:{}", WS_HOST, WS_PORT);
    tokio::spawn(async move {
        start_ws_server(&ws_addr, manager.clone()).await;
    });

    let http_addr = format!("{}:{}", HTTP_HOST, HTTP_PORT);
    let app = Router::new().merge(auth_route()).with_state(state);

    let listener = TcpListener::bind(&http_addr).await.unwrap();
    println!("HTTP server is currently running on port: {}", HTTP_PORT);
    serve(listener, app).await.unwrap()
}
