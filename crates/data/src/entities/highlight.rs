use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "highlight")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub highlight_id: Uuid,
    pub color: String,
    pub page_number: i32,
    pub book_id: Uuid,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::book::Entity",
        from = "Column::BookId",
        to = "super::book::Column::BookId"
    )]
    Book,
    #[sea_orm(has_many = "super::rect_f::Entity")]
    RectF,
}

impl Related<super::book::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Book.def()
    }
}
impl Related<super::rect_f::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::RectF.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
