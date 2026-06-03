mod auth;
mod config;
mod db;
mod handlers;
mod models;
mod routes;
mod state;

use axum::{Router, serve};
use tokio::net::TcpListener;

use crate::{
    config::config::{HOST, PORT},
    db::connection::connect_db,
    routes::auth_route::auth_route,
    state::app_state::AppState,
};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db = connect_db().await;

    let state = AppState { db };

    let addr = format!("{}:{}", HOST, PORT);
    let app = Router::new().merge(auth_route()).with_state(state);

    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("HTTP server is currently running on port: {}", PORT);
    serve(listener, app).await.unwrap()
}
