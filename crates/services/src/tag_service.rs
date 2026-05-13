use common::repo::{TagRepository, UserRepository};
use std::sync::Arc;

pub struct TagService {
    tag_repo: Arc<dyn TagRepository>,
    user_repo: Arc<dyn UserRepository>,
}

impl TagService {
    pub fn new(tag_repo: Arc<dyn TagRepository>, user_repo: Arc<dyn UserRepository>) -> Self {
        Self {
            tag_repo,
            user_repo,
        }
    }

    pub async fn get_user_id_by_email(&self, email: &str) -> Result<uuid::Uuid, common::AppError> {
        self.user_repo
            .find_by_email(email)
            .await?
            .map(|u| u.id)
            .ok_or_else(common::AppError::user_does_not_exist)
    }

    pub async fn update_tag(
        &self,
        user_id: &uuid::Uuid,
        tag: &common::domain::Tag,
    ) -> Result<(), common::AppError> {
        let existing = self
            .tag_repo
            .find_by_name_and_user(&tag.name, user_id)
            .await?;

        match existing {
            Some(existing_tag) if existing_tag.tag_id == tag.tag_id => {
                self.tag_repo.update(tag).await
            }
            Some(_) => Err(common::AppError::tag_name_exists()),
            None => self.tag_repo.create(tag).await,
        }
    }

    pub async fn delete_tag(
        &self,
        user_id: &uuid::Uuid,
        tag_id: &uuid::Uuid,
    ) -> Result<(), common::AppError> {
        self.tag_repo.delete(tag_id, user_id).await
    }
}
