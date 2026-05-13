use crate::domain::{Folder, Tag, User};
use async_trait::async_trait;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, crate::AppError>;
    async fn find_by_id(&self, id: &uuid::Uuid) -> Result<Option<User>, crate::AppError>;
    async fn create(&self, user: &User) -> Result<(), crate::AppError>;
    async fn update(&self, user: &User) -> Result<(), crate::AppError>;
    async fn delete(&self, id: &uuid::Uuid) -> Result<(), crate::AppError>;
    async fn confirm_email(&self, id: &uuid::Uuid) -> Result<(), crate::AppError>;
    async fn update_password_hash(
        &self,
        id: &uuid::Uuid,
        hash: &str,
    ) -> Result<(), crate::AppError>;
    async fn reset_ai_explanation_count(&self) -> Result<(), crate::AppError>;
    async fn reset_translation_count(&self) -> Result<(), crate::AppError>;
    async fn delete_unconfirmed_expired(&self) -> Result<(), crate::AppError>;
    async fn get_used_storage(&self, user_id: &uuid::Uuid) -> Result<i64, crate::AppError>;
    async fn find_by_customer_id(&self, customer_id: &str)
    -> Result<Option<User>, crate::AppError>;
}

#[async_trait]
pub trait TagRepository: Send + Sync {
    async fn find_by_user(&self, user_id: &uuid::Uuid) -> Result<Vec<Tag>, crate::AppError>;
    async fn create(&self, tag: &Tag) -> Result<(), crate::AppError>;
    async fn update(&self, tag: &Tag) -> Result<(), crate::AppError>;
    async fn delete(
        &self,
        tag_id: &uuid::Uuid,
        user_id: &uuid::Uuid,
    ) -> Result<(), crate::AppError>;
    async fn find_by_name_and_user(
        &self,
        name: &str,
        user_id: &uuid::Uuid,
    ) -> Result<Option<Tag>, crate::AppError>;
}

#[async_trait]
pub trait FolderRepository: Send + Sync {
    async fn get_tree(&self) -> Result<Folder, crate::AppError>;
    async fn save_tree(&self, folder: &Folder) -> Result<(), crate::AppError>;
}

#[async_trait]
pub trait EmailTokenRepository: Send + Sync {
    async fn create_token(
        &self,
        user_id: &uuid::Uuid,
        token: &str,
        token_type: &str,
        expires: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), crate::AppError>;
    async fn find_valid_token(
        &self,
        user_id: &uuid::Uuid,
        token: &str,
        token_type: &str,
    ) -> Result<bool, crate::AppError>;
    async fn consume_token(
        &self,
        user_id: &uuid::Uuid,
        token: &str,
        token_type: &str,
    ) -> Result<(), crate::AppError>;
    async fn cleanup_expired(&self) -> Result<(), crate::AppError>;
}
