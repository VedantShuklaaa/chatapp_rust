mod auth;
mod config;
mod db;
mod handlers;
mod models;
mod routes;
mod state;
mod ws;
mod repositories;

use std::{collections::HashMap, env, sync::Arc};

use axum::{Router, serve};
use tokio::{net::TcpListener, sync::Mutex};

use crate::{
    config::config::{HTTP_HOST, HTTP_PORT, WS_HOST, WS_PORT}, db::connection::connect_db, repositories::user_repository::PgUserRepository, routes::auth_route::auth_route, state::app_state::AppState, ws::{
        server::start_ws_server,
        types::{ConnectionManager, User},
    }
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();
    let users: User = Arc::new(Mutex::new(HashMap::new()));
    let jwt_secret = Arc::new(env::var("JWT_SECRET").expect("JWT_SECRET must be set"));
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = connect_db(&database_url).await;
    let user_repo = Arc::new(PgUserRepository::new(db.clone()));

    let state = AppState {
        db,
        users,
        jwt_secret,
        user_repo,
    };
    let ws_state = state.clone();
    let http_state = state.clone();

    let manager = ConnectionManager::new();

    let ws_addr = format!("{}:{}", WS_HOST, WS_PORT);
    tokio::spawn(async move {
        start_ws_server(&ws_addr, manager.clone(), ws_state).await;
    });

    let http_addr = format!("{}:{}", HTTP_HOST, HTTP_PORT);
    let app = Router::new().merge(auth_route()).with_state(http_state);

    let listener = TcpListener::bind(&http_addr).await.unwrap();
    println!("HTTP server is currently running on port: {}", HTTP_PORT);
    serve(listener, app).await.unwrap()
}
