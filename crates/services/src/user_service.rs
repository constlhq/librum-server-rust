use common::AppConfig;
use common::dto::{ChangePasswordRequest, JsonPatchOp};
use common::repo::{BookRepository, EmailTokenRepository, TagRepository, UserRepository};
use infra::auth::{TokenType, generate_token, hash_password};
use std::sync::Arc;

pub struct UserService {
    user_repo: Arc<dyn UserRepository>,
    book_repo: Arc<dyn BookRepository>,
    tag_repo: Arc<dyn TagRepository>,
    token_repo: Arc<dyn EmailTokenRepository>,
    #[allow(dead_code)]
    config: AppConfig,
    storage: infra::StorageEngine,
}

impl UserService {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        book_repo: Arc<dyn BookRepository>,
        tag_repo: Arc<dyn TagRepository>,
        token_repo: Arc<dyn EmailTokenRepository>,
        #[allow(dead_code)] config: AppConfig,
        storage: infra::StorageEngine,
    ) -> Self {
        Self {
            user_repo,
            book_repo,
            tag_repo,
            token_repo,
            config,
            storage,
        }
    }

    pub fn storage_ref(&self) -> &infra::StorageEngine {
        &self.storage
    }

    pub async fn get_user(&self, email: &str) -> Result<common::domain::User, common::AppError> {
        let mut user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(common::AppError::user_does_not_exist)?;

        // Recalculate actual used storage from book files
        let books = self.book_repo.find_by_user(&user.id).await?;
        let mut total: i64 = 0;
        for book in &books {
            if let Ok(size) = <infra::StorageEngine as infra::BookStorage>::book_size(
                &self.storage,
                &book.book_id,
            )
            .await
            {
                total += size;
            }
        }
        user.used_book_storage = total;

        // Populate tags
        user.tags = self.tag_repo.find_by_user(&user.id).await?;
        Ok(user)
    }

    pub async fn patch_user(
        &self,
        email: &str,
        ops: &[JsonPatchOp],
    ) -> Result<(), common::AppError> {
        let mut user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(common::AppError::user_does_not_exist)?;

        for op in ops {
            if op.op != "replace" {
                continue;
            }
            match op.path.as_str() {
                "name" => {
                    if let Some(name) = op.value.as_str() {
                        if name.len() < 2 {
                            return Err(common::AppError::name_too_short());
                        }
                        if name.len() > 150 {
                            return Err(common::AppError::name_too_long());
                        }
                        user.name = name.to_string();
                    }
                }
                "profilePictureLastUpdated" => {
                    if let Some(date_str) = op.value.as_str() {
                        if let Ok(dt) =
                            chrono::NaiveDateTime::parse_from_str(date_str, "%d.%m.%Y %H:%M:%S")
                        {
                            user.profile_picture_last_updated = dt.and_utc();
                        }
                    }
                }
                "hasProfilePicture" => {
                    if let Some(v) = op.value.as_str() {
                        user.has_profile_picture = v == "true";
                    } else if let Some(v) = op.value.as_bool() {
                        user.has_profile_picture = v;
                    }
                }
                _ => {}
            }
        }

        self.user_repo.update(&user).await?;
        Ok(())
    }

    pub async fn change_password(
        &self,
        email: &str,
        req: &ChangePasswordRequest,
    ) -> Result<(), common::AppError> {
        if req.input.len() < 4 {
            return Err(common::AppError::invalid_data(
                "Password must be at least 4 characters",
            ));
        }

        let user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(common::AppError::user_does_not_exist)?;

        let hash =
            hash_password(&req.input).map_err(|e| common::AppError::Internal(e.to_string()))?;
        self.user_repo.update_password_hash(&user.id, &hash).await?;
        Ok(())
    }

    pub async fn forgot_password(&self, email: &str) -> Result<(), common::AppError> {
        let user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(common::AppError::user_does_not_exist)?;

        let token = generate_token();
        self.token_repo
            .create_token(
                &user.id,
                &token,
                TokenType::ResetPassword.as_str(),
                chrono::Utc::now() + chrono::Duration::hours(1),
            )
            .await?;

        Ok(())
    }

    pub async fn reset_password(
        &self,
        _email: &str,
        _token: &str,
        _new_password: &str,
    ) -> Result<(), common::AppError> {
        // TODO: Implement reset password with token validation
        Err(common::AppError::unknown("Not yet implemented"))
    }

    pub async fn delete_user(&self, email: &str) -> Result<(), common::AppError> {
        let user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(common::AppError::user_does_not_exist)?;
        self.user_repo.delete(&user.id).await?;
        Ok(())
    }
}
