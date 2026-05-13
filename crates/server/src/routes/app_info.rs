use axum::{Router, extract::State, routing::get};
use services::AppInfoService;
use std::sync::Arc;

pub fn routes(app_info_service: Arc<AppInfoService>) -> Router {
    Router::new()
        .route("/appinfo/health", get(health))
        .route("/appinfo/latest-version", get(latest_version))
        .with_state(app_info_service)
}

async fn health(State(svc): State<Arc<AppInfoService>>) -> String {
    svc.health().to_string()
}

async fn latest_version(State(svc): State<Arc<AppInfoService>>) -> String {
    svc.latest_version().await
}
