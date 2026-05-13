use axum::{
    Json, Router,
    extract::{Multipart, Path, State},
    http::StatusCode,
    routing::{delete, get, patch, post},
};
use common::dto::{ChangePasswordRequest, JsonPatchOp};
use infra::ProfilePictureStorage;
use infra::middleware::AuthUser;
use services::UserService;
use std::sync::Arc;

pub fn routes(user_service: Arc<UserService>) -> Router {
    Router::new()
        .route("/user", get(get_user))
        .route("/user", patch(patch_user))
        .route("/user", post(change_password))
        .route("/user", delete(delete_user))
        .route("/user/resetPassword", post(reset_password))
        .route("/user/forgotPassword/{email}", post(forgot_password))
        .route("/user/profilePicture", get(get_profile_picture))
        .route("/user/profilePicture", post(upload_profile_picture))
        .route("/user/profilePicture", delete(delete_profile_picture))
        .with_state(user_service)
}

async fn get_user(
    auth: AuthUser,
    State(svc): State<Arc<UserService>>,
) -> Result<Json<common::domain::User>, common::AppError> {
    let user = svc.get_user(auth.email()).await?;
    Ok(Json(user))
}

async fn patch_user(
    auth: AuthUser,
    State(svc): State<Arc<UserService>>,
    Json(ops): Json<Vec<JsonPatchOp>>,
) -> Result<StatusCode, common::AppError> {
    svc.patch_user(auth.email(), &ops).await?;
    Ok(StatusCode::OK)
}

async fn change_password(
    auth: AuthUser,
    State(svc): State<Arc<UserService>>,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<StatusCode, common::AppError> {
    svc.change_password(auth.email(), &req).await?;
    Ok(StatusCode::OK)
}

async fn delete_user(
    auth: AuthUser,
    State(svc): State<Arc<UserService>>,
) -> Result<StatusCode, common::AppError> {
    svc.delete_user(auth.email()).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn forgot_password(
    Path(email): Path<String>,
    State(svc): State<Arc<UserService>>,
) -> Result<StatusCode, common::AppError> {
    svc.forgot_password(&email).await?;
    Ok(StatusCode::OK)
}

async fn reset_password(
    State(svc): State<Arc<UserService>>,
    Json(body): Json<serde_json::Value>,
) -> Result<StatusCode, common::AppError> {
    let email = body["email"].as_str().unwrap_or("");
    let token = body["token"].as_str().unwrap_or("");
    let password = body["password"].as_str().unwrap_or("");
    svc.reset_password(email, token, password).await?;
    Ok(StatusCode::OK)
}

async fn get_profile_picture(
    auth: AuthUser,
    State(svc): State<Arc<UserService>>,
) -> Result<axum::response::Response, common::AppError> {
    let user = svc.get_user(auth.email()).await?;
    let storage = svc.storage_ref();
    let data = storage
        .download_pfp(&user.email)
        .await
        .map_err(|e| common::AppError::Internal(e.to_string()))?;
    Ok(axum::response::Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "image/jpeg")
        .body(axum::body::Body::from(data))
        .unwrap())
}

async fn upload_profile_picture(
    auth: AuthUser,
    State(svc): State<Arc<UserService>>,
    mut multipart: Multipart,
) -> Result<StatusCode, common::AppError> {
    let user = svc.get_user(auth.email()).await?;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| common::AppError::Internal(e.to_string()))?
    {
        let data = field
            .bytes()
            .await
            .map_err(|e| common::AppError::Internal(e.to_string()))?;
        let storage = svc.storage_ref();
        storage
            .upload_pfp(&user.email, &data)
            .await
            .map_err(|e| common::AppError::Internal(e.to_string()))?;
    }
    Ok(StatusCode::OK)
}

async fn delete_profile_picture(
    auth: AuthUser,
    State(svc): State<Arc<UserService>>,
) -> Result<StatusCode, common::AppError> {
    let user = svc.get_user(auth.email()).await?;
    let storage = svc.storage_ref();
    storage
        .delete_pfp(&user.email)
        .await
        .map_err(|e| common::AppError::Internal(e.to_string()))?;
    Ok(StatusCode::OK)
}
