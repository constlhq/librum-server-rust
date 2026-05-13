use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "rect_f")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub rect_f_id: Uuid,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub highlight_id: Uuid,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::highlight::Entity",
        from = "Column::HighlightId",
        to = "super::highlight::Column::HighlightId"
    )]
    Highlight,
}

impl Related<super::highlight::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Highlight.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
