use crate::{
    auth::jwt::sign_token,
    models::user::{AuthUser, User},
    repositories::user_repository::UserRepoError,
    state::app_state::AppState,
};
use anyhow::Result;
use axum::{Json, extract::State, http::StatusCode};
use bcrypt::{DEFAULT_COST, hash, verify};

pub async fn signup(
    State(state): State<AppState>,
    Json(payload): Json<AuthUser>,
) -> Result<Json<String>, StatusCode> {
    let hashed = tokio::task::spawn_blocking(move || hash(&payload.password, DEFAULT_COST))
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "error occured");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .map_err(|e| {
            tracing::error!(error = %e, "error occured");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    state
        .user_repo
        .create(&payload.username, &hashed)
        .await
        .map_err(|e| match e {
            UserRepoError::AlreadyExists => StatusCode::CONFLICT,
            _ => {
                tracing::error!(error = %e, "user already exist");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        })?;

    Ok(Json("user created successfully".to_string()))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AuthUser>,
) -> Result<Json<String>, StatusCode> {
    let user = state
        .user_repo
        .find_by_username(&payload.username)
        .await
        .map_err(|e| match e {
            UserRepoError::NotFound => StatusCode::UNAUTHORIZED,
            _ => {
                tracing::error!(error = %e, "cannot find user");
                StatusCode::NOT_FOUND
            }
        })?;

    let valid = verify(&payload.password, &user.password).map_err(|e| {
        tracing::error!(error = %e, "invalid password");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if !valid {
        return Err(StatusCode::UNAUTHORIZED);
    };

    let token = sign_token(&state.jwt_secret, user.username, user.id).map_err(|e| {
        tracing::error!(error = %e, "error signing token");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(token))
}
