use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::api::handlers::{auth, hosts, presets, results, tests};
use crate::AppState;

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let api_routes = Router::new()
        // Health check
        .route("/health", get(health_check))
        // Auth routes
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        // Host routes
        .route("/hosts", get(hosts::list_hosts).post(hosts::create_host))
        .route(
            "/hosts/{id}",
            get(hosts::get_host)
                .put(hosts::update_host)
                .delete(hosts::delete_host),
        )
        .route("/hosts/{id}/test", post(hosts::test_connection))
        // Preset routes
        .route("/presets", get(presets::list_presets).post(presets::create_preset))
        .route(
            "/presets/{id}",
            get(presets::get_preset)
                .put(presets::update_preset)
                .delete(presets::delete_preset),
        )
        // Test routes
        .route("/tests", get(tests::list_tests).post(tests::create_test))
        .route("/tests/{id}", get(tests::get_test).delete(tests::cancel_test))
        .route("/tests/{id}/results", get(tests::get_test_results))
        // Results routes
        .route("/results", get(results::query_results))
        .route("/results/compare", get(results::compare_results));

    Router::new()
        .nest("/api", api_routes)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

async fn health_check() -> &'static str {
    "OK"
}
