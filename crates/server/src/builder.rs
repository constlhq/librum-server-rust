use common::AppConfig;
use data::{
    DbBookRepository, DbEmailTokenRepository, DbFolderRepository, DbTagRepository, DbUserRepository,
};
use infra::SmtpSender;
use sea_orm::Database;
use services::{
    AiService, AppInfoService, AuthenticationService, BookService, FolderService, TagService,
    UserService,
};
use std::sync::Arc;

pub async fn build_app(cfg: AppConfig) -> Result<axum::Router, Box<dyn std::error::Error>> {
    let db = Database::connect(&cfg.database_url()).await?;
    data::run_migrations(&db).await?;

    let user_repo = Arc::new(DbUserRepository::new(db.clone()));
    let book_repo = Arc::new(DbBookRepository::new(db.clone()));
    let tag_repo = Arc::new(DbTagRepository::new(db.clone()));
    let folder_repo = Arc::new(DbFolderRepository::new(db.clone()));
    let token_repo = Arc::new(DbEmailTokenRepository::new(db.clone()));

    let auth_service = Arc::new(AuthenticationService::new(
        user_repo.clone(),
        token_repo.clone(),
        cfg.clone(),
    ));
    let storage = infra::StorageEngine::new(&cfg)?;
    tracing::info!("Storage backend: {}", storage.backend());
    let user_service = Arc::new(UserService::new(
        user_repo.clone(),
        book_repo.clone(),
        tag_repo.clone(),
        token_repo.clone(),
        cfg.clone(),
        storage.clone(),
    ));
    let book_service = Arc::new(BookService::new(
        book_repo.clone(),
        user_repo.clone(),
        storage.clone(),
    ));
    let tag_service = Arc::new(TagService::new(tag_repo.clone(), user_repo.clone()));
    let folder_service = Arc::new(FolderService::new(folder_repo.clone()));
    let ai_service = Arc::new(AiService::new(
        cfg.openai_token.clone(),
        cfg.deepl_token.clone(),
    ));
    let app_info_service = Arc::new(AppInfoService::new());

    if let (Some(admin_email), Some(admin_password)) = (&cfg.admin_email, &cfg.admin_password) {
        seed_admin(&auth_service, admin_email, admin_password).await;
    }

    let _email_sender = SmtpSender::new(&cfg);

    // Start background jobs
    crate::jobs::start_background_jobs(user_repo.clone()).await?;

    let cfg_arc = Arc::new(cfg.clone());

    let router = crate::routes::build_router(
        auth_service,
        user_service,
        book_service,
        tag_service,
        folder_service,
        ai_service,
        app_info_service,
    );

    let config_for_middleware = cfg_arc.clone();
    let inject_config = axum::middleware::from_fn(
        move |mut req: axum::extract::Request, next: axum::middleware::Next| {
            req.extensions_mut().insert(config_for_middleware.clone());
            async move { next.run(req).await }
        },
    );

    let app = router
        .layer(axum::middleware::from_fn(
            infra::middleware::register_rate_limit,
        ))
        .layer(axum::middleware::from_fn(infra::jwt_middleware))
        .layer(inject_config)
        .layer(tower_http::cors::CorsLayer::permissive())
        .layer(tower_http::trace::TraceLayer::new_for_http());

    Ok(app)
}

async fn seed_admin(auth_service: &AuthenticationService, email: &str, password: &str) {
    if auth_service
        .check_if_email_confirmed(email)
        .await
        .unwrap_or(false)
    {
        return;
    }
    let req = common::dto::RegisterRequest {
        name: "Admin".into(),
        email: email.to_string(),
        password: password.to_string(),
    };
    match auth_service.register_admin(&req).await {
        Ok(()) => tracing::info!("Admin user created: {email}"),
        Err(e) => tracing::info!("Admin user may already exist: {e}"),
    }
}
