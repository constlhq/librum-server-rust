use common::AppConfig;
use common::dto::{LoginRequest, RegisterRequest};
use common::repo::{EmailTokenRepository, UserRepository};
use infra::auth::{TokenType, create_jwt, generate_token, hash_password, verify_password};
use std::sync::Arc;

pub struct AuthenticationService {
    user_repo: Arc<dyn UserRepository>,
    token_repo: Arc<dyn EmailTokenRepository>,
    config: AppConfig,
}

impl AuthenticationService {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        token_repo: Arc<dyn EmailTokenRepository>,
        config: AppConfig,
    ) -> Self {
        Self {
            user_repo,
            token_repo,
            config,
        }
    }

    /// Register an admin user with pre-confirmed email (for seeding).
    pub async fn register_admin(&self, req: &RegisterRequest) -> Result<(), common::AppError> {
        if let Some(mut existing) = self.user_repo.find_by_email(&req.email).await? {
            // Update password and confirm existing admin
            let hash = hash_password(&req.password)
                .map_err(|e| common::AppError::Internal(e.to_string()))?;
            existing.password_hash = hash;
            existing.email_confirmed = true;
            existing.role = "Admin".into();
            self.user_repo.update(&existing).await?;
            tracing::info!("Admin user updated: {}", req.email);
            return Ok(());
        }
        let password_hash =
            hash_password(&req.password).map_err(|e| common::AppError::Internal(e.to_string()))?;
        let now = chrono::Utc::now();
        let user = common::domain::User {
            id: uuid::Uuid::new_v4(),
            email: req.email.clone(),
            password_hash,
            name: req.name.clone(),
            first_name: String::new(),
            last_name: String::new(),
            email_confirmed: true, // pre-confirmed
            role: "Admin".into(),
            account_creation: now,
            ai_explanation_requests_made_today: 0,
            translation_requests_made_today: 0,
            root_folder_id: None,
            has_profile_picture: false,
            profile_picture_last_updated: now,
            used_book_storage: 0,
            book_storage_limit: self.config.book_storage_limit,
            account_last_downgraded: chrono::DateTime::from_timestamp(253402300799, 0).unwrap(),
            tags: Vec::new(),
        };
        self.user_repo.create(&user).await?;
        tracing::info!("Admin user created: {}", req.email);
        Ok(())
    }

    pub async fn register(&self, req: &RegisterRequest) -> Result<(), common::AppError> {
        // Validate
        if req.name.len() < 2 {
            return Err(common::AppError::name_too_short());
        }
        if req.name.len() > 150 {
            return Err(common::AppError::name_too_long());
        }
        if req.email.len() < 5 || req.email.len() > 60 {
            return Err(common::AppError::invalid_data("Invalid email length"));
        }

        // Check duplicate
        if self.user_repo.find_by_email(&req.email).await?.is_some() {
            return Err(common::AppError::user_with_email_exists());
        }

        let password_hash =
            hash_password(&req.password).map_err(|e| common::AppError::Internal(e.to_string()))?;

        let now = chrono::Utc::now();
        let user = common::domain::User {
            id: uuid::Uuid::new_v4(),
            email: req.email.clone(),
            password_hash,
            name: req.name.clone(),
            first_name: String::new(),
            last_name: String::new(),
            email_confirmed: false,
            role: "Basic".into(),
            account_creation: now,
            ai_explanation_requests_made_today: 0,
            translation_requests_made_today: 0,
            root_folder_id: None,
            has_profile_picture: false,
            profile_picture_last_updated: now,
            used_book_storage: 0,
            book_storage_limit: self.config.book_storage_limit,
            account_last_downgraded: chrono::DateTime::from_timestamp(253402300799, 0).unwrap(),
            tags: Vec::new(),
        };

        self.user_repo.create(&user).await?;

        // Generate and store email confirmation token
        let token = generate_token();
        self.token_repo
            .create_token(
                &user.id,
                &token,
                TokenType::ConfirmEmail.as_str(),
                now + chrono::Duration::hours(24),
            )
            .await?;

        // Send email (non-blocking, fire-and-forget)
        // When we wire email service, call it here

        Ok(())
    }

    pub async fn login(&self, req: &LoginRequest) -> Result<String, common::AppError> {
        let user = self
            .user_repo
            .find_by_email(&req.email)
            .await?
            .ok_or_else(common::AppError::email_or_password_wrong)?;

        if !user.email_confirmed {
            return Err(common::AppError::account_not_confirmed());
        }

        let valid = verify_password(&req.password, &user.password_hash)
            .map_err(|e| common::AppError::Internal(e.to_string()))?;

        if !valid {
            return Err(common::AppError::email_or_password_wrong());
        }

        create_jwt(&user.email, &self.config.jwt_key, &self.config.jwt_issuer)
            .map_err(|e| common::AppError::Internal(e.to_string()))
    }

    pub async fn confirm_email(&self, email: &str, token: &str) -> Result<(), common::AppError> {
        let user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(common::AppError::user_does_not_exist)?;

        if user.email_confirmed {
            return Ok(()); // already confirmed
        }

        let valid = self
            .token_repo
            .find_valid_token(&user.id, token, TokenType::ConfirmEmail.as_str())
            .await?;

        if !valid {
            return Err(common::AppError::invalid_data("Invalid or expired token"));
        }

        self.token_repo
            .consume_token(&user.id, token, TokenType::ConfirmEmail.as_str())
            .await?;
        self.user_repo.confirm_email(&user.id).await?;

        Ok(())
    }

    pub async fn check_if_email_confirmed(&self, email: &str) -> Result<bool, common::AppError> {
        let user = self
            .user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(common::AppError::user_does_not_exist)?;
        Ok(user.email_confirmed)
    }
}
