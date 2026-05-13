use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Html,
    routing::{get, post},
};
use common::dto::{LoginRequest, RegisterRequest};
use services::AuthenticationService;
use std::{collections::HashMap, sync::Arc};
use validator::Validate;

pub fn routes(auth_service: Arc<AuthenticationService>) -> Router {
    Router::new()
        .route("/authentication/register", post(register))
        .route("/authentication/login", post(login))
        .route(
            "/authentication/checkIfEmailConfirmed/{email}",
            get(check_if_email_confirmed),
        )
        .route("/authentication/confirmEmail", get(confirm_email))
        .with_state(auth_service)
}

async fn register(
    State(auth): State<Arc<AuthenticationService>>,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, ()), common::AppError> {
    if let Err(e) = req.validate() {
        return Err(common::AppError::invalid_data(e.to_string()));
    }
    auth.register(&req).await?;
    Ok((StatusCode::CREATED, ()))
}

async fn login(
    State(auth): State<Arc<AuthenticationService>>,
    Json(req): Json<LoginRequest>,
) -> Result<axum::response::Response, common::AppError> {
    if let Err(e) = req.validate() {
        return Err(common::AppError::invalid_data(e.to_string()));
    }
    let token = auth.login(&req).await?;
    Ok(axum::response::Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "text/plain")
        .body(axum::body::Body::from(token))
        .unwrap())
}

async fn check_if_email_confirmed(
    State(auth): State<Arc<AuthenticationService>>,
    Path(email): Path<String>,
) -> Result<String, common::AppError> {
    let confirmed = auth.check_if_email_confirmed(&email).await?;
    Ok(if confirmed { "true" } else { "false" }.to_string())
}

async fn confirm_email(
    State(auth): State<Arc<AuthenticationService>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Html<String>, common::AppError> {
    let email = params.get("email").cloned().unwrap_or_default();
    let token = params.get("token").cloned().unwrap_or_default();

    match auth.confirm_email(&email, &token).await {
        Ok(()) => Ok(Html(
            "<h1>Email Confirmed!</h1><p>Your email has been confirmed. You can now log in.</p>"
                .into(),
        )),
        Err(_) => Ok(Html(
            "<h1>Confirmation Failed</h1><p>The link is invalid or expired.</p>".into(),
        )),
    }
}
