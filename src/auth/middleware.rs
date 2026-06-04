use axum::{
    extract::Request,
    http::{StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use futures_util::StreamExt;
use futures_util::future::ok;
use std::fmt;
use tokio::net::TcpStream;
use tokio_tungstenite::{WebSocketStream, tungstenite::Message};

use crate::auth::jwt::verify_token;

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

pub async fn auth_middleware(mut req: Request, next: Next) -> Result<Response, AuthError> {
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
    let claims = verify_token(token).await.map_err(|e| {
        tracing::error!(error = %e, "invalid token");
        AuthError(StatusCode::UNAUTHORIZED)
    })?;

    // 4. Insert claims into extensions
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

pub async fn authenticate_user(
    ws_receiver: &mut futures_util::stream::SplitStream<WebSocketStream<TcpStream>>,
) -> Result<String, String> {
    let msg = ws_receiver
        .next()
        .await
        .ok_or("No auth message received")?
        .map_err(|e| {
            tracing::error!(error = %e, "failed to read auth message");
        });

    let token = match msg {
        Ok(Message::Text(text)) => text,
        _ => {
            return Err("Expected text token".to_string());
        }
    };

    let claims = verify_token(&token).await.map_err(|e| {
        tracing::error!(error = %e, "invalid token");
        format!("invalid token: {e}")
    })?;
    Ok(claims.sub)
}
