use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "user")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub name: String,
    pub email_confirmed: bool,
    pub account_creation: DateTimeUtc,
    pub ai_explanation_requests_made_today: i32,
    pub translation_requests_made_today: i32,
    pub root_folder_id: Option<Uuid>,
    pub has_profile_picture: bool,
    pub profile_picture_last_updated: DateTimeUtc,
    pub used_book_storage: i64,
    pub book_storage_limit: i64,
    pub account_last_downgraded: DateTimeUtc,
    pub role: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::book::Entity")]
    Book,
    #[sea_orm(has_many = "super::tag::Entity")]
    Tag,
}

impl Related<super::book::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Book.def()
    }
}

impl Related<super::tag::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Tag.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
