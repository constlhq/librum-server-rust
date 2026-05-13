use common::repo::{BookRepository, UserRepository};
use infra::{BookStorage, CoverStorage};
use std::sync::Arc;

pub struct BookService {
    book_repo: Arc<dyn BookRepository>,
    user_repo: Arc<dyn UserRepository>,
    storage: infra::StorageEngine,
}

impl BookService {
    pub fn new(
        book_repo: Arc<dyn BookRepository>,
        user_repo: Arc<dyn UserRepository>,
        storage: infra::StorageEngine,
    ) -> Self {
        Self {
            book_repo,
            user_repo,
            storage,
        }
    }

    pub fn storage_ref(&self) -> &infra::StorageEngine {
        &self.storage
    }

    async fn resolve_user_id(&self, email: &str) -> Result<uuid::Uuid, common::AppError> {
        self.user_repo
            .find_by_email(email)
            .await?
            .map(|u| u.id)
            .ok_or_else(common::AppError::user_does_not_exist)
    }

    pub async fn create_book_by_email(
        &self,
        email: &str,
        book: &common::domain::Book,
    ) -> Result<(), common::AppError> {
        let uid = self.resolve_user_id(email).await?;
        self.book_repo.create(&uid, book).await
    }

    pub async fn get_books_by_email(
        &self,
        email: &str,
    ) -> Result<Vec<common::domain::Book>, common::AppError> {
        let uid = self.resolve_user_id(email).await?;
        self.book_repo.find_by_user(&uid).await
    }

    pub async fn update_book_by_email(
        &self,
        email: &str,
        book: &common::domain::Book,
    ) -> Result<(), common::AppError> {
        let uid = self.resolve_user_id(email).await?;
        self.book_repo.update(&uid, book).await
    }

    pub async fn delete_books_by_email(
        &self,
        email: &str,
        book_ids: &[uuid::Uuid],
    ) -> Result<(), common::AppError> {
        let uid = self.resolve_user_id(email).await?;
        for id in book_ids {
            self.storage.delete_book(id).await.ok();
            self.storage.delete_cover(id).await.ok();
        }
        self.book_repo.delete(&uid, book_ids).await
    }

    pub async fn get_book_by_email(
        &self,
        email: &str,
        book_id: &uuid::Uuid,
    ) -> Result<Option<common::domain::Book>, common::AppError> {
        let uid = self.resolve_user_id(email).await?;
        self.book_repo.find_by_id(&uid, book_id).await
    }

    pub async fn upload_book_file_by_email(
        &self,
        email: &str,
        guid: &uuid::Uuid,
        reader: Box<dyn tokio::io::AsyncRead + Send + Unpin>,
    ) -> Result<(), common::AppError> {
        let uid = self.resolve_user_id(email).await?;
        self.book_repo
            .find_by_id(&uid, guid)
            .await?
            .ok_or_else(common::AppError::no_book_with_id)?;
        self.storage
            .upload_book(guid, reader)
            .await
            .map_err(|e| common::AppError::Internal(e.to_string()))?;
        Ok(())
    }

    pub async fn download_book_file_by_email(
        &self,
        email: &str,
        guid: &uuid::Uuid,
    ) -> Result<(Box<dyn tokio::io::AsyncRead + Send + Unpin>, i64, String), common::AppError> {
        let uid = self.resolve_user_id(email).await?;
        let book = self
            .book_repo
            .find_by_id(&uid, guid)
            .await?
            .ok_or_else(common::AppError::no_book_with_id)?;
        let ext = book.extension.clone();
        let (reader, size) = self
            .storage
            .download_book(guid)
            .await
            .map_err(|_| common::AppError::no_book_with_id())?;
        Ok((reader, size, ext))
    }
}
