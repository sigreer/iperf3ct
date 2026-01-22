use axum::{
    extract::{Path, State},
    Json,
};
use sea_orm::{ActiveModelTrait, EntityTrait, Set, QueryOrder, ColumnTrait, QueryFilter};
use uuid::Uuid;
use chrono::Utc;

use crate::api::auth::AuthUser;
use crate::db::entities::{test_run, test_result, TestRun, TestResult, Host, TestPreset};
use crate::error::{AppError, Result};
use crate::models::{CreateTestRequest, TestRunResponse, TestResultResponse, TestStatus};
use crate::iperf::TestCoordinator;
use crate::AppState;

pub async fn list_tests(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<TestRunResponse>>> {
    let tests = TestRun::find()
        .order_by_desc(test_run::Column::CreatedAt)
        .all(&state.db)
        .await?;

    let response: Vec<TestRunResponse> = tests
        .into_iter()
        .map(|t| TestRunResponse {
            id: t.id,
            client_host_id: t.client_host_id,
            server_host_id: t.server_host_id,
            preset_id: t.preset_id,
            custom_args: t.custom_args,
            status: t.status,
            started_at: t.started_at,
            completed_at: t.completed_at,
            created_at: t.created_at,
        })
        .collect();

    Ok(Json(response))
}

pub async fn get_test(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TestRunResponse>> {
    let test = TestRun::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Test run {} not found", id)))?;

    Ok(Json(TestRunResponse {
        id: test.id,
        client_host_id: test.client_host_id,
        server_host_id: test.server_host_id,
        preset_id: test.preset_id,
        custom_args: test.custom_args,
        status: test.status,
        started_at: test.started_at,
        completed_at: test.completed_at,
        created_at: test.created_at,
    }))
}

pub async fn create_test(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateTestRequest>,
) -> Result<Json<TestRunResponse>> {
    // Check if there's already a running test
    let running = TestRun::find()
        .filter(test_run::Column::Status.eq(TestStatus::Running.to_string()))
        .one(&state.db)
        .await?;

    if running.is_some() {
        return Err(AppError::BadRequest(
            "A test is already running. Please wait for it to complete.".to_string(),
        ));
    }

    // Validate hosts exist
    let client_host = Host::find_by_id(payload.client_host_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Client host not found".to_string()))?;

    let server_host = Host::find_by_id(payload.server_host_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Server host not found".to_string()))?;

    // Get preset if specified
    let preset = if let Some(preset_id) = payload.preset_id {
        Some(
            TestPreset::find_by_id(preset_id)
                .one(&state.db)
                .await?
                .ok_or_else(|| AppError::NotFound("Preset not found".to_string()))?,
        )
    } else {
        None
    };

    // Create test run record
    let test_id = Uuid::new_v4();
    let now = Utc::now();

    let new_test = test_run::ActiveModel {
        id: Set(test_id),
        client_host_id: Set(payload.client_host_id),
        server_host_id: Set(payload.server_host_id),
        preset_id: Set(payload.preset_id),
        custom_args: Set(payload.custom_args.clone()),
        status: Set(TestStatus::Pending.to_string()),
        error_message: Set(None),
        started_at: Set(None),
        completed_at: Set(None),
        created_at: Set(now),
    };

    let test = new_test.insert(&state.db).await?;

    // Spawn test execution in background
    let state_clone = state.clone();
    let test_id_clone = test_id;
    let iperf_args = preset
        .as_ref()
        .map(|p| p.iperf_args.clone())
        .or(payload.custom_args)
        .unwrap_or_else(|| serde_json::json!({"protocol": "tcp", "duration": 10}));

    tokio::spawn(async move {
        if let Err(e) = run_test(
            &state_clone,
            test_id_clone,
            &client_host,
            &server_host,
            &iperf_args,
        )
        .await
        {
            tracing::error!("Test {} failed: {:?}", test_id_clone, e);
            // Update test status to failed
            if let Err(db_err) = update_test_status(
                &state_clone,
                test_id_clone,
                TestStatus::Failed,
                Some(e.to_string()),
            )
            .await
            {
                tracing::error!("Failed to update test status: {:?}", db_err);
            }
        }
    });

    Ok(Json(TestRunResponse {
        id: test.id,
        client_host_id: test.client_host_id,
        server_host_id: test.server_host_id,
        preset_id: test.preset_id,
        custom_args: test.custom_args,
        status: test.status,
        started_at: test.started_at,
        completed_at: test.completed_at,
        created_at: test.created_at,
    }))
}

async fn run_test(
    state: &AppState,
    test_id: Uuid,
    client_host: &crate::db::entities::host::Model,
    server_host: &crate::db::entities::host::Model,
    iperf_args: &serde_json::Value,
) -> Result<()> {
    // Update status to running
    update_test_status(state, test_id, TestStatus::Running, None).await?;

    // Mark start time
    let mut test: test_run::ActiveModel = TestRun::find_by_id(test_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Test not found".to_string()))?
        .into();
    test.started_at = Set(Some(Utc::now()));
    test.update(&state.db).await?;

    // Decrypt credentials
    let client_creds = state.encryption.decrypt(&client_host.credentials_encrypted)?;
    let server_creds = state.encryption.decrypt(&server_host.credentials_encrypted)?;

    let client_auth: crate::models::AuthType = client_host.auth_type.parse()
        .map_err(|e: String| AppError::Internal(e))?;
    let server_auth: crate::models::AuthType = server_host.auth_type.parse()
        .map_err(|e: String| AppError::Internal(e))?;

    // Execute test
    let coordinator = TestCoordinator::new();
    let result = coordinator
        .execute(
            &server_host.hostname,
            server_host.port as u16,
            &server_host.username,
            &server_auth,
            &server_creds,
            &client_host.hostname,
            client_host.port as u16,
            &client_host.username,
            &client_auth,
            &client_creds,
            iperf_args,
        )
        .await?;

    // Store result
    let summary = extract_summary(&result);
    let new_result = test_result::ActiveModel {
        id: Set(Uuid::new_v4()),
        test_run_id: Set(test_id),
        raw_json: Set(result),
        summary: Set(summary),
        created_at: Set(Utc::now()),
    };
    new_result.insert(&state.db).await?;

    // Update status to completed
    update_test_status(state, test_id, TestStatus::Completed, None).await?;

    // Mark completion time
    let mut test: test_run::ActiveModel = TestRun::find_by_id(test_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Test not found".to_string()))?
        .into();
    test.completed_at = Set(Some(Utc::now()));
    test.update(&state.db).await?;

    Ok(())
}

async fn update_test_status(
    state: &AppState,
    test_id: Uuid,
    status: TestStatus,
    error_message: Option<String>,
) -> Result<()> {
    let test = TestRun::find_by_id(test_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Test not found".to_string()))?;

    let mut active: test_run::ActiveModel = test.into();
    active.status = Set(status.to_string());
    if error_message.is_some() {
        active.error_message = Set(error_message);
    }
    active.update(&state.db).await?;

    Ok(())
}

fn extract_summary(raw_json: &serde_json::Value) -> serde_json::Value {
    // Extract key metrics from iperf3 output
    let end = raw_json.get("end");
    let start = raw_json.get("start");

    let protocol = start
        .and_then(|s| s.get("test_start"))
        .and_then(|ts| ts.get("protocol"))
        .and_then(|p| p.as_str())
        .unwrap_or("unknown");

    let sum_sent = end.and_then(|e| e.get("sum_sent"));
    let sum_received = end.and_then(|e| e.get("sum_received"));
    let cpu = end.and_then(|e| e.get("cpu_utilization_percent"));

    serde_json::json!({
        "protocol": protocol,
        "duration_seconds": sum_sent.and_then(|s| s.get("seconds")).and_then(|v| v.as_f64()).unwrap_or(0.0),
        "bytes_sent": sum_sent.and_then(|s| s.get("bytes")).and_then(|v| v.as_i64()).unwrap_or(0),
        "bytes_received": sum_received.and_then(|s| s.get("bytes")).and_then(|v| v.as_i64()).unwrap_or(0),
        "bits_per_second_sent": sum_sent.and_then(|s| s.get("bits_per_second")).and_then(|v| v.as_f64()).unwrap_or(0.0),
        "bits_per_second_received": sum_received.and_then(|s| s.get("bits_per_second")).and_then(|v| v.as_f64()).unwrap_or(0.0),
        "retransmits": sum_sent.and_then(|s| s.get("retransmits")).and_then(|v| v.as_i64()),
        "cpu_host": cpu.and_then(|c| c.get("host_total")).and_then(|v| v.as_f64()).unwrap_or(0.0),
        "cpu_remote": cpu.and_then(|c| c.get("remote_total")).and_then(|v| v.as_f64()).unwrap_or(0.0),
    })
}

pub async fn get_test_results(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TestResultResponse>> {
    let result = TestResult::find()
        .filter(test_result::Column::TestRunId.eq(id))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Results for test {} not found", id)))?;

    Ok(Json(TestResultResponse {
        id: result.id,
        test_run_id: result.test_run_id,
        raw_json: result.raw_json,
        summary: result.summary,
        created_at: result.created_at,
    }))
}

pub async fn cancel_test(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>> {
    let test = TestRun::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Test {} not found", id)))?;

    let status: TestStatus = test.status.parse().unwrap_or(TestStatus::Pending);

    if status != TestStatus::Running && status != TestStatus::Pending {
        return Err(AppError::BadRequest(format!(
            "Cannot cancel test with status: {}",
            test.status
        )));
    }

    update_test_status(&state, id, TestStatus::Cancelled, Some("Cancelled by user".to_string())).await?;

    Ok(Json(serde_json::json!({ "message": "Test cancelled" })))
}
