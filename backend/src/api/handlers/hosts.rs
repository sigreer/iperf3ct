use axum::{
    extract::{Path, State},
    Json,
};
use sea_orm::{ActiveModelTrait, EntityTrait, Set, QueryOrder};
use uuid::Uuid;
use chrono::Utc;

use crate::api::auth::AuthUser;
use crate::db::entities::{host, Host};
use crate::error::{AppError, Result};
use crate::models::{CreateHostRequest, HostResponse, TestConnectionResponse, UpdateHostRequest};
use crate::ssh::SshClient;
use crate::AppState;

pub async fn list_hosts(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<HostResponse>>> {
    let hosts = Host::find()
        .order_by_asc(host::Column::Name)
        .all(&state.db)
        .await?;

    let response: Vec<HostResponse> = hosts
        .into_iter()
        .map(|h| HostResponse {
            id: h.id,
            name: h.name,
            hostname: h.hostname,
            port: h.port,
            username: h.username,
            auth_type: h.auth_type,
            os_type: h.os_type,
            created_at: h.created_at,
            updated_at: h.updated_at,
        })
        .collect();

    Ok(Json(response))
}

pub async fn get_host(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<HostResponse>> {
    let host = Host::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Host {} not found", id)))?;

    Ok(Json(HostResponse {
        id: host.id,
        name: host.name,
        hostname: host.hostname,
        port: host.port,
        username: host.username,
        auth_type: host.auth_type,
        os_type: host.os_type,
        created_at: host.created_at,
        updated_at: host.updated_at,
    }))
}

pub async fn create_host(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateHostRequest>,
) -> Result<Json<HostResponse>> {
    let encrypted_creds = state.encryption.encrypt(&payload.credentials)?;
    let now = Utc::now();

    let new_host = host::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(payload.name),
        hostname: Set(payload.hostname),
        port: Set(payload.port.unwrap_or(22)),
        username: Set(payload.username),
        auth_type: Set(payload.auth_type.to_string()),
        credentials_encrypted: Set(encrypted_creds),
        os_type: Set(payload.os_type.to_string()),
        created_at: Set(now),
        updated_at: Set(now),
    };

    let host = new_host.insert(&state.db).await?;

    Ok(Json(HostResponse {
        id: host.id,
        name: host.name,
        hostname: host.hostname,
        port: host.port,
        username: host.username,
        auth_type: host.auth_type,
        os_type: host.os_type,
        created_at: host.created_at,
        updated_at: host.updated_at,
    }))
}

pub async fn update_host(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateHostRequest>,
) -> Result<Json<HostResponse>> {
    let existing = Host::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Host {} not found", id)))?;

    let mut active: host::ActiveModel = existing.into();

    if let Some(name) = payload.name {
        active.name = Set(name);
    }
    if let Some(hostname) = payload.hostname {
        active.hostname = Set(hostname);
    }
    if let Some(port) = payload.port {
        active.port = Set(port);
    }
    if let Some(username) = payload.username {
        active.username = Set(username);
    }
    if let Some(auth_type) = payload.auth_type {
        active.auth_type = Set(auth_type.to_string());
    }
    if let Some(credentials) = payload.credentials {
        let encrypted = state.encryption.encrypt(&credentials)?;
        active.credentials_encrypted = Set(encrypted);
    }
    if let Some(os_type) = payload.os_type {
        active.os_type = Set(os_type.to_string());
    }

    active.updated_at = Set(Utc::now());

    let host = active.update(&state.db).await?;

    Ok(Json(HostResponse {
        id: host.id,
        name: host.name,
        hostname: host.hostname,
        port: host.port,
        username: host.username,
        auth_type: host.auth_type,
        os_type: host.os_type,
        created_at: host.created_at,
        updated_at: host.updated_at,
    }))
}

pub async fn delete_host(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>> {
    let result = Host::delete_by_id(id).exec(&state.db).await?;

    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("Host {} not found", id)));
    }

    Ok(Json(serde_json::json!({ "message": "Host deleted successfully" })))
}

pub async fn test_connection(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TestConnectionResponse>> {
    let host = Host::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Host {} not found", id)))?;

    let credentials = state.encryption.decrypt(&host.credentials_encrypted)?;
    let auth_type: crate::models::AuthType = host.auth_type.parse()
        .map_err(|e: String| AppError::Internal(e))?;

    let start = std::time::Instant::now();

    match SshClient::connect(
        &host.hostname,
        host.port as u16,
        &host.username,
        &auth_type,
        &credentials,
    )
    .await
    {
        Ok(mut client) => {
            let latency = start.elapsed().as_millis() as u64;
            // Try running a simple command to verify the connection works
            match client.execute("echo 'Connection test successful'").await {
                Ok(_) => Ok(Json(TestConnectionResponse {
                    success: true,
                    message: "Connection successful".to_string(),
                    latency_ms: Some(latency),
                })),
                Err(e) => Ok(Json(TestConnectionResponse {
                    success: false,
                    message: format!("Connected but command failed: {}", e),
                    latency_ms: Some(latency),
                })),
            }
        }
        Err(e) => Ok(Json(TestConnectionResponse {
            success: false,
            message: format!("Connection failed: {}", e),
            latency_ms: None,
        })),
    }
}
