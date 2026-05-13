use crate::db_err;
use async_trait::async_trait;
use common::repo::EmailTokenRepository;
use sea_orm::*;
use sea_query::Expr;
use uuid::Uuid;

use super::super::entities::email_token;

pub struct DbEmailTokenRepository {
    db: DatabaseConnection,
}

impl DbEmailTokenRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl EmailTokenRepository for DbEmailTokenRepository {
    async fn create_token(
        &self,
        user_id: &Uuid,
        token: &str,
        token_type: &str,
        expires: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), common::AppError> {
        let model = email_token::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(*user_id),
            token: Set(token.to_string()),
            token_type: Set(token_type.to_string()),
            expires_at: Set(expires),
            created_at: Set(chrono::Utc::now()),
            used: Set(false),
        };
        email_token::Entity::insert(model)
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn find_valid_token(
        &self,
        user_id: &Uuid,
        token: &str,
        token_type: &str,
    ) -> Result<bool, common::AppError> {
        let now = chrono::Utc::now();
        let result = email_token::Entity::find()
            .filter(email_token::Column::UserId.eq(*user_id))
            .filter(email_token::Column::Token.eq(token))
            .filter(email_token::Column::TokenType.eq(token_type))
            .filter(email_token::Column::Used.eq(false))
            .filter(email_token::Column::ExpiresAt.gt(now))
            .one(&self.db)
            .await
            .map_err(db_err)?;
        Ok(result.is_some())
    }

    async fn consume_token(
        &self,
        user_id: &Uuid,
        token: &str,
        token_type: &str,
    ) -> Result<(), common::AppError> {
        email_token::Entity::update_many()
            .col_expr(email_token::Column::Used, Expr::value(true))
            .filter(email_token::Column::UserId.eq(*user_id))
            .filter(email_token::Column::Token.eq(token))
            .filter(email_token::Column::TokenType.eq(token_type))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn cleanup_expired(&self) -> Result<(), common::AppError> {
        let cutoff = chrono::Utc::now() - chrono::Duration::days(7);
        email_token::Entity::delete_many()
            .filter(email_token::Column::ExpiresAt.lt(cutoff))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}
