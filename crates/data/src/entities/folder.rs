use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "folder")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub folder_id: Uuid,
    pub name: String,
    pub color: String,
    pub icon: String,
    pub description: String,
    pub last_modified: String,
    pub index_in_parent: i32,
    pub parent_folder_id: Option<Uuid>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "Entity",
        from = "Column::ParentFolderId",
        to = "Column::FolderId"
    )]
    Parent,
}

impl ActiveModelBehavior for ActiveModel {}
