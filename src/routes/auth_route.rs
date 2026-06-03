use axum::{Router, routing::post};

use crate::{
    handlers::auth_handler::{login, signup},
    state::app_state::AppState,
};

pub fn auth_route() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/signup", post(signup))
}
