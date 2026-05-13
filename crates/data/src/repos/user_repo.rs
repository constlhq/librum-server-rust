use crate::db_err;
use async_trait::async_trait;
use common::domain::User;
use common::repo::UserRepository;
use sea_orm::*;
use sea_query::Expr;
use uuid::Uuid;

use super::super::entities::user;

pub struct DbUserRepository {
    db: DatabaseConnection,
}

impl DbUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn model_to_domain(m: user::Model) -> User {
    User {
        id: m.id,
        email: m.email,
        password_hash: m.password_hash,
        name: m.name,
        first_name: String::new(),
        last_name: String::new(),
        email_confirmed: m.email_confirmed,
        role: m.role,
        account_creation: m.account_creation,
        ai_explanation_requests_made_today: m.ai_explanation_requests_made_today,
        translation_requests_made_today: m.translation_requests_made_today,
        root_folder_id: m.root_folder_id,
        has_profile_picture: m.has_profile_picture,
        profile_picture_last_updated: m.profile_picture_last_updated,
        used_book_storage: m.used_book_storage,
        book_storage_limit: m.book_storage_limit,
        account_last_downgraded: m.account_last_downgraded,
        tags: Vec::new(),
    }
}

#[async_trait]
impl UserRepository for DbUserRepository {
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, common::AppError> {
        let result = user::Entity::find()
            .filter(user::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(db_err)?;
        Ok(result.map(model_to_domain))
    }

    async fn find_by_id(&self, id: &Uuid) -> Result<Option<User>, common::AppError> {
        let result = user::Entity::find_by_id(*id)
            .one(&self.db)
            .await
            .map_err(db_err)?;
        Ok(result.map(model_to_domain))
    }

    async fn create(&self, user: &User) -> Result<(), common::AppError> {
        let model = user::ActiveModel {
            id: Set(user.id),
            email: Set(user.email.clone()),
            password_hash: Set(user.password_hash.clone()),
            name: Set(user.name.clone()),
            email_confirmed: Set(user.email_confirmed),
            account_creation: Set(user.account_creation),
            ai_explanation_requests_made_today: Set(0),
            translation_requests_made_today: Set(0),
            root_folder_id: Set(user.root_folder_id),
            has_profile_picture: Set(false),
            profile_picture_last_updated: Set(chrono::Utc::now()),
            used_book_storage: Set(0),
            book_storage_limit: Set(1_073_741_824),
            account_last_downgraded: Set(chrono::DateTime::from_timestamp(253402300799, 0).unwrap()),
            role: Set("Basic".into()),
        };
        user::Entity::insert(model)
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update(&self, user: &User) -> Result<(), common::AppError> {
        let mut model: user::ActiveModel = user::Entity::find_by_id(user.id)
            .one(&self.db)
            .await
            .map_err(db_err)?
            .ok_or_else(common::AppError::user_does_not_exist)?
            .into();
        model.name = Set(user.name.clone());
        model.has_profile_picture = Set(user.has_profile_picture);
        model.profile_picture_last_updated = Set(user.profile_picture_last_updated);
        model.root_folder_id = Set(user.root_folder_id);
        model.used_book_storage = Set(user.used_book_storage);
        model.book_storage_limit = Set(user.book_storage_limit);
        model.password_hash = Set(user.password_hash.clone());
        model.email_confirmed = Set(user.email_confirmed);
        model.role = Set(user.role.clone());
        model.ai_explanation_requests_made_today = Set(user.ai_explanation_requests_made_today);
        model.translation_requests_made_today = Set(user.translation_requests_made_today);
        model.update(&self.db).await.map_err(db_err)?;
        Ok(())
    }

    async fn delete(&self, id: &Uuid) -> Result<(), common::AppError> {
        user::Entity::delete_by_id(*id)
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn confirm_email(&self, id: &Uuid) -> Result<(), common::AppError> {
        user::Entity::update_many()
            .col_expr(user::Column::EmailConfirmed, Expr::value(true))
            .filter(user::Column::Id.eq(*id))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update_password_hash(&self, id: &Uuid, hash: &str) -> Result<(), common::AppError> {
        user::Entity::update_many()
            .col_expr(user::Column::PasswordHash, Expr::value(hash))
            .filter(user::Column::Id.eq(*id))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn reset_ai_explanation_count(&self) -> Result<(), common::AppError> {
        user::Entity::update_many()
            .col_expr(user::Column::AiExplanationRequestsMadeToday, Expr::value(0))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn reset_translation_count(&self) -> Result<(), common::AppError> {
        user::Entity::update_many()
            .col_expr(user::Column::TranslationRequestsMadeToday, Expr::value(0))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn delete_unconfirmed_expired(&self) -> Result<(), common::AppError> {
        let cutoff = chrono::Utc::now() - chrono::Duration::days(1);
        user::Entity::delete_many()
            .filter(user::Column::EmailConfirmed.eq(false))
            .filter(user::Column::AccountCreation.lt(cutoff))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn get_used_storage(&self, user_id: &Uuid) -> Result<i64, common::AppError> {
        let u = user::Entity::find_by_id(*user_id)
            .one(&self.db)
            .await
            .map_err(db_err)?;
        Ok(u.map(|u| u.used_book_storage).unwrap_or(0))
    }

    async fn find_by_customer_id(
        &self,
        _customer_id: &str,
    ) -> Result<Option<User>, common::AppError> {
        // Self-hosted does not use Stripe customer IDs
        Ok(None)
    }
}
