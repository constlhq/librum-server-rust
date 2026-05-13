use crate::db_err;
use async_trait::async_trait;
use common::domain::Tag;
use common::repo::TagRepository;
use sea_orm::*;
use sea_query::Expr;
use uuid::Uuid;

use super::super::entities::tag;

pub struct DbTagRepository {
    db: DatabaseConnection,
}

impl DbTagRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn model_to_domain(m: tag::Model) -> Tag {
    Tag {
        tag_id: m.tag_id,
        name: m.name,
        creation_date: m.creation_date,
        user_id: Some(m.user_id),
    }
}

#[async_trait]
impl TagRepository for DbTagRepository {
    async fn find_by_user(&self, user_id: &Uuid) -> Result<Vec<Tag>, common::AppError> {
        let tags = tag::Entity::find()
            .filter(tag::Column::UserId.eq(*user_id))
            .all(&self.db)
            .await
            .map_err(db_err)?;
        Ok(tags.into_iter().map(model_to_domain).collect())
    }

    async fn create(&self, tag: &Tag) -> Result<(), common::AppError> {
        let model = tag::ActiveModel {
            tag_id: Set(tag.tag_id),
            name: Set(tag.name.clone()),
            creation_date: Set(tag.creation_date),
            user_id: Set(tag.user_id.unwrap()),
        };
        tag::Entity::insert(model)
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn update(&self, tag: &Tag) -> Result<(), common::AppError> {
        tag::Entity::update_many()
            .col_expr(tag::Column::Name, Expr::value(tag.name.clone()))
            .filter(tag::Column::TagId.eq(tag.tag_id))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn delete(&self, tag_id: &Uuid, user_id: &Uuid) -> Result<(), common::AppError> {
        tag::Entity::delete_by_id(*tag_id)
            .filter(tag::Column::UserId.eq(*user_id))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn find_by_name_and_user(
        &self,
        name: &str,
        user_id: &Uuid,
    ) -> Result<Option<Tag>, common::AppError> {
        let result = tag::Entity::find()
            .filter(tag::Column::Name.eq(name))
            .filter(tag::Column::UserId.eq(*user_id))
            .one(&self.db)
            .await
            .map_err(db_err)?;
        Ok(result.map(model_to_domain))
    }
}
