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
    config::config::{HOST, PORT},
    db::connection::connect_db,
    routes::auth_route::auth_route,
    state::app_state::AppState, ws::types::User,
};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db = connect_db().await;
    let users: User = Arc::new(Mutex::new(HashMap::new()));

    let state = AppState { db, users};

    let addr = format!("{}:{}", HOST, PORT);
    let app = Router::new().merge(auth_route()).with_state(state);

    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("HTTP server is currently running on port: {}", PORT);
    serve(listener, app).await.unwrap()
}
