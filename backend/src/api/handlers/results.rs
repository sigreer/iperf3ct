use axum::{
    extract::{Query, State},
    Json,
};
use sea_orm::{EntityTrait, QueryOrder, ColumnTrait, QueryFilter, JoinType, RelationTrait, QuerySelect};
use uuid::Uuid;

use crate::api::auth::AuthUser;
use crate::db::entities::{test_run, test_result, TestRun, TestResult};
use crate::error::{AppError, Result};
use crate::models::{ResultsQuery, CompareQuery, TestResultResponse, TestRunResponse};
use crate::AppState;

#[derive(serde::Serialize)]
pub struct ResultWithTest {
    pub result: TestResultResponse,
    pub test: TestRunResponse,
}

pub async fn query_results(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<ResultsQuery>,
) -> Result<Json<Vec<ResultWithTest>>> {
    let mut query = TestResult::find()
        .join(JoinType::InnerJoin, test_result::Relation::TestRun.def())
        .order_by_desc(test_result::Column::CreatedAt);

    // Apply filters
    if let Some(host_id) = params.host_id {
        query = query.filter(
            test_run::Column::ClientHostId.eq(host_id)
                .or(test_run::Column::ServerHostId.eq(host_id))
        );
    }

    if let Some(preset_id) = params.preset_id {
        query = query.filter(test_run::Column::PresetId.eq(preset_id));
    }

    if let Some(status) = params.status {
        query = query.filter(test_run::Column::Status.eq(status));
    }

    if let Some(from) = params.from {
        query = query.filter(test_result::Column::CreatedAt.gte(from));
    }

    if let Some(to) = params.to {
        query = query.filter(test_result::Column::CreatedAt.lte(to));
    }

    // Apply pagination
    if let Some(limit) = params.limit {
        query = query.limit(limit as u64);
    }
    if let Some(offset) = params.offset {
        query = query.offset(offset as u64);
    }

    let results = query.all(&state.db).await?;

    // Fetch associated test runs
    let mut response = Vec::new();
    for result in results {
        let test = TestRun::find_by_id(result.test_run_id)
            .one(&state.db)
            .await?
            .ok_or_else(|| AppError::Internal("Test run not found for result".to_string()))?;

        response.push(ResultWithTest {
            result: TestResultResponse {
                id: result.id,
                test_run_id: result.test_run_id,
                raw_json: result.raw_json,
                summary: result.summary,
                created_at: result.created_at,
            },
            test: TestRunResponse {
                id: test.id,
                client_host_id: test.client_host_id,
                server_host_id: test.server_host_id,
                preset_id: test.preset_id,
                custom_args: test.custom_args,
                status: test.status,
                started_at: test.started_at,
                completed_at: test.completed_at,
                created_at: test.created_at,
            },
        });
    }

    Ok(Json(response))
}

#[derive(serde::Serialize)]
pub struct CompareResult {
    pub tests: Vec<CompareItem>,
}

#[derive(serde::Serialize)]
pub struct CompareItem {
    pub test_id: Uuid,
    pub client_host_id: Uuid,
    pub server_host_id: Uuid,
    pub preset_id: Option<Uuid>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub summary: serde_json::Value,
}

pub async fn compare_results(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<CompareQuery>,
) -> Result<Json<CompareResult>> {
    let test_ids: Vec<Uuid> = params
        .test_ids
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    if test_ids.is_empty() {
        return Err(AppError::BadRequest("No valid test IDs provided".to_string()));
    }

    if test_ids.len() > 10 {
        return Err(AppError::BadRequest("Maximum 10 tests can be compared at once".to_string()));
    }

    let mut items = Vec::new();

    for test_id in test_ids {
        let test = TestRun::find_by_id(test_id)
            .one(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Test {} not found", test_id)))?;

        let result = TestResult::find()
            .filter(test_result::Column::TestRunId.eq(test_id))
            .one(&state.db)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("Results for test {} not found", test_id)))?;

        items.push(CompareItem {
            test_id: test.id,
            client_host_id: test.client_host_id,
            server_host_id: test.server_host_id,
            preset_id: test.preset_id,
            created_at: test.created_at,
            summary: result.summary,
        });
    }

    Ok(Json(CompareResult { tests: items }))
}
