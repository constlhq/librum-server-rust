use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use infra::middleware::AuthUser;
use services::FolderService;
use std::sync::Arc;

pub fn routes(folder_service: Arc<FolderService>) -> Router {
    Router::new()
        .route("/folder", get(get_folders))
        .route("/folder/update", post(update_folders))
        .with_state(folder_service)
}

async fn get_folders(
    _auth: AuthUser,
    State(svc): State<Arc<FolderService>>,
) -> Result<Json<common::domain::Folder>, common::AppError> {
    let tree = svc.get_tree().await?;
    Ok(Json(tree))
}

async fn update_folders(
    _auth: AuthUser,
    State(svc): State<Arc<FolderService>>,
    Json(tree): Json<common::domain::Folder>,
) -> Result<StatusCode, common::AppError> {
    svc.update_tree(&tree).await?;
    Ok(StatusCode::OK)
}
