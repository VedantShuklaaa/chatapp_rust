use axum::{
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use futures_util::StreamExt;
use std::fmt;
use tokio::net::TcpStream;
use tokio_tungstenite::{WebSocketStream, tungstenite::Message};

use crate::{auth::jwt::verify_token, models::message::ClientMessage, state::app_state::AppState};

#[derive(Debug)]
pub struct AuthError(StatusCode);

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        (self.0, "Unauthorized").into_response()
    }
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl std::error::Error for AuthError {}

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AuthError> {
    // 1. Get Authorization header
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or(AuthError(StatusCode::UNAUTHORIZED))?;

    // 2. Strip "Bearer " prefix
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(AuthError(StatusCode::UNAUTHORIZED))?;

    // 3. Verify token
    let claims = verify_token(&state.jwt_secret, token).map_err(|e| {
        tracing::error!(error = %e, "invalid token");
        AuthError(StatusCode::UNAUTHORIZED)
    })?;

    // 4. Insert claims into extensions
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

pub async fn authenticate_user(
    ws_receiver: &mut futures_util::stream::SplitStream<WebSocketStream<TcpStream>>,
    secret: &str,
) -> Result<String, String> {
    let msg = tokio::time::timeout(std::time::Duration::from_secs(5), ws_receiver.next())
        .await
        .map_err(|_| "auth timeout".to_string())? // timeout
        .ok_or("connection closed".to_string())? // stream ended
        .map_err(|e| format!("ws error: {e}"))?; // tungstenite error

    let text = match msg {
        Message::Text(t) => t,
        _ => return Err("expected text message".to_string()),
    };

    // parse the envelope
    let parsed: ClientMessage =
        serde_json::from_str(&text).map_err(|_| "invalid json".to_string())?;

    let token = match parsed {
        ClientMessage::Auth { token } => token,
        _ => return Err("first message must be auth".to_string()),
    };

    let claims = verify_token(&token, secret)
        .map_err(|e| format!("invalid token: {e}"))?;

    Ok(claims.sub)
}
