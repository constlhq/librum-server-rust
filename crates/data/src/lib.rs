mod entities;
mod migration;
mod repos;

pub(crate) fn db_err(e: sea_orm::DbErr) -> common::AppError {
    common::AppError::Internal(e.to_string())
}

pub use migration::run_migrations;
pub use repos::book_repo::DbBookRepository;
pub use repos::folder_repo::DbFolderRepository;
pub use repos::tag_repo::DbTagRepository;
pub use repos::token_repo::DbEmailTokenRepository;
pub use repos::user_repo::DbUserRepository;
