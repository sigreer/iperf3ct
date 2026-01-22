use axum::{
    extract::{Path, State},
    Json,
};
use sea_orm::{ActiveModelTrait, EntityTrait, Set, QueryOrder};
use uuid::Uuid;
use chrono::Utc;

use crate::api::auth::AuthUser;
use crate::db::entities::{test_preset, TestPreset};
use crate::error::{AppError, Result};
use crate::models::{CreatePresetRequest, PresetResponse, UpdatePresetRequest};
use crate::AppState;

pub async fn list_presets(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<PresetResponse>>> {
    let presets = TestPreset::find()
        .order_by_asc(test_preset::Column::Name)
        .all(&state.db)
        .await?;

    let response: Vec<PresetResponse> = presets
        .into_iter()
        .map(|p| PresetResponse {
            id: p.id,
            name: p.name,
            description: p.description,
            iperf_args: p.iperf_args,
            created_at: p.created_at,
        })
        .collect();

    Ok(Json(response))
}

pub async fn get_preset(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PresetResponse>> {
    let preset = TestPreset::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Preset {} not found", id)))?;

    Ok(Json(PresetResponse {
        id: preset.id,
        name: preset.name,
        description: preset.description,
        iperf_args: preset.iperf_args,
        created_at: preset.created_at,
    }))
}

pub async fn create_preset(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreatePresetRequest>,
) -> Result<Json<PresetResponse>> {
    let new_preset = test_preset::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(payload.name),
        description: Set(payload.description),
        iperf_args: Set(payload.iperf_args),
        created_at: Set(Utc::now()),
    };

    let preset = new_preset.insert(&state.db).await?;

    Ok(Json(PresetResponse {
        id: preset.id,
        name: preset.name,
        description: preset.description,
        iperf_args: preset.iperf_args,
        created_at: preset.created_at,
    }))
}

pub async fn update_preset(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePresetRequest>,
) -> Result<Json<PresetResponse>> {
    let existing = TestPreset::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Preset {} not found", id)))?;

    let mut active: test_preset::ActiveModel = existing.into();

    if let Some(name) = payload.name {
        active.name = Set(name);
    }
    if let Some(description) = payload.description {
        active.description = Set(Some(description));
    }
    if let Some(iperf_args) = payload.iperf_args {
        active.iperf_args = Set(iperf_args);
    }

    let preset = active.update(&state.db).await?;

    Ok(Json(PresetResponse {
        id: preset.id,
        name: preset.name,
        description: preset.description,
        iperf_args: preset.iperf_args,
        created_at: preset.created_at,
    }))
}

pub async fn delete_preset(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>> {
    let result = TestPreset::delete_by_id(id).exec(&state.db).await?;

    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("Preset {} not found", id)));
    }

    Ok(Json(serde_json::json!({ "message": "Preset deleted successfully" })))
}

// Seed default presets
pub async fn seed_default_presets(state: &AppState) -> Result<()> {
    use sea_orm::QueryFilter;
    use sea_orm::ColumnTrait;

    let existing = TestPreset::find()
        .filter(test_preset::Column::Name.eq("TCP Bandwidth"))
        .one(&state.db)
        .await?;

    if existing.is_some() {
        return Ok(()); // Already seeded
    }

    let presets = vec![
        ("TCP Bandwidth", "Standard TCP bandwidth test (10 seconds)", serde_json::json!({
            "protocol": "tcp",
            "duration": 10,
            "parallel": 1
        })),
        ("TCP Long Duration", "Extended TCP test (60 seconds)", serde_json::json!({
            "protocol": "tcp",
            "duration": 60,
            "parallel": 1
        })),
        ("TCP Parallel Streams", "TCP with 4 parallel streams", serde_json::json!({
            "protocol": "tcp",
            "duration": 10,
            "parallel": 4
        })),
        ("UDP 1Gbps", "UDP test targeting 1 Gbps", serde_json::json!({
            "protocol": "udp",
            "duration": 10,
            "bandwidth": "1G"
        })),
        ("UDP 10Gbps", "UDP test targeting 10 Gbps", serde_json::json!({
            "protocol": "udp",
            "duration": 10,
            "bandwidth": "10G"
        })),
        ("TCP Reverse", "TCP test in reverse direction (server sends)", serde_json::json!({
            "protocol": "tcp",
            "duration": 10,
            "reverse": true
        })),
        ("TCP Bidirectional", "TCP bidirectional test", serde_json::json!({
            "protocol": "tcp",
            "duration": 10,
            "bidirectional": true
        })),
    ];

    for (name, description, args) in presets {
        let preset = test_preset::ActiveModel {
            id: Set(Uuid::new_v4()),
            name: Set(name.to_string()),
            description: Set(Some(description.to_string())),
            iperf_args: Set(args),
            created_at: Set(Utc::now()),
        };
        preset.insert(&state.db).await?;
    }

    tracing::info!("Seeded {} default test presets", 7);
    Ok(())
}
