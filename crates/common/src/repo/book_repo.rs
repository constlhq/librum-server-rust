use crate::domain::Book;
use async_trait::async_trait;

#[async_trait]
pub trait BookRepository: Send + Sync {
    async fn create(&self, user_id: &uuid::Uuid, book: &Book) -> Result<(), crate::AppError>;
    async fn find_by_user(&self, user_id: &uuid::Uuid) -> Result<Vec<Book>, crate::AppError>;
    async fn update(&self, user_id: &uuid::Uuid, book: &Book) -> Result<(), crate::AppError>;
    async fn delete(
        &self,
        user_id: &uuid::Uuid,
        book_ids: &[uuid::Uuid],
    ) -> Result<(), crate::AppError>;
    async fn find_by_id(
        &self,
        user_id: &uuid::Uuid,
        book_id: &uuid::Uuid,
    ) -> Result<Option<Book>, crate::AppError>;
}
