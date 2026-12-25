use axum::{Json, extract::State};

use crate::{
    AppState,
    error::AppError,
    models::user::{LoginRequest, LoginResponse},
};

/// POST /api/auth/login
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let access_token = state
        .user_service
        .login(&state.db, &state.jwt_encoding_key, payload)
        .await?;
    Ok(Json(LoginResponse { access_token }))
}
