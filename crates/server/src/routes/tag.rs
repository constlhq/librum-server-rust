use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, put},
};
use common::dto::TagRequest;
use infra::middleware::AuthUser;
use services::TagService;
use std::sync::Arc;
use uuid::Uuid;

pub fn routes(tag_service: Arc<TagService>) -> Router {
    Router::new()
        .route("/tag", put(update_tag))
        .route("/tag/{uuid}", delete(delete_tag))
        .with_state(tag_service)
}

async fn update_tag(
    auth: AuthUser,
    State(svc): State<Arc<TagService>>,
    Json(tag): Json<TagRequest>,
) -> Result<(StatusCode, ()), common::AppError> {
    let user = svc.get_user_id_by_email(auth.email()).await?;
    let domain_tag = common::domain::Tag {
        tag_id: tag.tag_id,
        name: tag.name,
        creation_date: chrono::Utc::now(),
        user_id: Some(user),
    };
    svc.update_tag(&user, &domain_tag).await?;
    Ok((StatusCode::CREATED, ()))
}

async fn delete_tag(
    auth: AuthUser,
    Path(tag_id): Path<Uuid>,
    State(svc): State<Arc<TagService>>,
) -> Result<StatusCode, common::AppError> {
    let user_id = svc.get_user_id_by_email(auth.email()).await?;
    svc.delete_tag(&user_id, &tag_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
