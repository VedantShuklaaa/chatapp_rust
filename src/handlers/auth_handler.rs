use crate::{
    auth::jwt::{Claims, sign_token},
    models::user::{AuthUser, User},
    state::app_state::AppState,
};
use anyhow::Result;
use axum::{Extension, Json, extract::State, http::StatusCode};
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

    sqlx::query(
        r#"
		INSERT INTO users
	    (username, password)
		VALUES ($1, $2)
		"#,
    )
    .bind(&payload.username)
    .bind(hashed)
    .execute(&state.db)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "error creating user");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json("user created successfully".to_string()))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<AuthUser>,
) -> Result<Json<String>, StatusCode> {
    let user = sqlx::query_as::<_, User>(
        r#"
		SELECT id, username, password, created_at
		FROM users
		WHERE username = $1
		"#,
    )
    .bind(&payload.username)
    .fetch_one(&state.db)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "cannot find user");
        StatusCode::NOT_FOUND
    })?;

    let valid = verify(&payload.password, &user.password).map_err(|e| {
        tracing::error!(error = %e, "invalid password");
        StatusCode::UNAUTHORIZED
    })?;

    if !valid {
        return Err(StatusCode::UNAUTHORIZED);
    };

    let token = sign_token(user.username, user.id).await.map_err(|e| {
        tracing::error!(error = %e, "error signing token");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(token))
}
