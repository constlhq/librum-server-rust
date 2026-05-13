pub mod ai;
pub mod app_info;
pub mod authentication;
pub mod book;
pub mod folder;
pub mod tag;
pub mod user;

use axum::Router;

/// Build the complete router with all routes.
pub fn build_router(
    auth_service: std::sync::Arc<services::AuthenticationService>,
    user_service: std::sync::Arc<services::UserService>,
    book_service: std::sync::Arc<services::BookService>,
    tag_service: std::sync::Arc<services::TagService>,
    folder_service: std::sync::Arc<services::FolderService>,
    ai_service: std::sync::Arc<services::AiService>,
    app_info_service: std::sync::Arc<services::AppInfoService>,
) -> Router {
    Router::new()
        .merge(authentication::routes(auth_service))
        .merge(user::routes(user_service))
        .merge(book::routes(book_service))
        .merge(tag::routes(tag_service))
        .merge(folder::routes(folder_service))
        .merge(ai::routes(ai_service))
        .merge(app_info::routes(app_info_service))
}
