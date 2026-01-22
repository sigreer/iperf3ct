use axum::{extract::State, Json};
use sea_orm::{EntityTrait, QueryFilter, ColumnTrait, ActiveModelTrait, Set};
use uuid::Uuid;
use chrono::Utc;

use crate::api::auth::{create_token, hash_password, verify_password, AuthUser};
use crate::db::entities::{user, User};
use crate::error::{AppError, Result};
use crate::models::{LoginRequest, LoginResponse, UserInfo};
use crate::AppState;

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>> {
    let user = User::find()
        .filter(user::Column::Username.eq(&payload.username))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

    let valid = verify_password(&payload.password, &user.password_hash)?;
    if !valid {
        return Err(AppError::Unauthorized("Invalid credentials".to_string()));
    }

    let token = create_token(user.id, &user.username, &state.config.jwt_secret)?;

    Ok(Json(LoginResponse {
        token,
        user: UserInfo {
            id: user.id,
            username: user.username,
        },
    }))
}

pub async fn me(auth: AuthUser) -> Result<Json<UserInfo>> {
    Ok(Json(UserInfo {
        id: auth.user_id,
        username: auth.username,
    }))
}

pub async fn logout() -> Result<Json<serde_json::Value>> {
    // For JWT, logout is handled client-side by removing the token
    Ok(Json(serde_json::json!({ "message": "Logged out successfully" })))
}

// Helper to create initial admin user if none exists
pub async fn ensure_admin_user(state: &AppState) -> Result<()> {
    let existing = User::find()
        .filter(user::Column::Username.eq("admin"))
        .one(&state.db)
        .await?;

    if existing.is_none() {
        let password_hash = hash_password("admin")?;

        let new_user = user::ActiveModel {
            id: Set(Uuid::new_v4()),
            username: Set("admin".to_string()),
            password_hash: Set(password_hash),
            created_at: Set(Utc::now()),
        };

        new_user.insert(&state.db).await?;
        tracing::info!("Created default admin user (username: admin, password: admin)");
    }

    Ok(())
}
