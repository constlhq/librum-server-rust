use crate::db_err;
use async_trait::async_trait;
use common::domain::Folder;
use common::repo::FolderRepository;
use sea_orm::*;
use uuid::Uuid;

use super::super::entities::folder;

pub struct DbFolderRepository {
    db: DatabaseConnection,
}

impl DbFolderRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

/// Reconstruct the folder tree from a flat list.
/// The root folder has parent_folder_id = NULL.
fn build_tree(flat: Vec<folder::Model>) -> Option<Folder> {
    // Find root (no parent)
    let root = flat.iter().find(|f| f.parent_folder_id.is_none())?;

    let mut root_domain = model_to_domain(root.clone());
    root_domain.children = build_children(root.folder_id, &flat);
    Some(root_domain)
}

fn build_children(parent_id: Uuid, flat: &[folder::Model]) -> Vec<Folder> {
    flat.iter()
        .filter(|f| f.parent_folder_id == Some(parent_id))
        .map(|f| {
            let mut domain = model_to_domain(f.clone());
            domain.children = build_children(f.folder_id, flat);
            domain
        })
        .collect()
}

fn model_to_domain(m: folder::Model) -> Folder {
    Folder {
        folder_id: m.folder_id,
        name: m.name,
        color: m.color,
        icon: m.icon,
        description: m.description,
        last_modified: m.last_modified,
        index_in_parent: m.index_in_parent,
        parent_folder_id: m.parent_folder_id,
        children: Vec::new(),
    }
}

fn flatten_domain_tree(f: &Folder, parent_id: Option<Uuid>) -> Vec<folder::ActiveModel> {
    let mut result = Vec::new();
    result.push(folder::ActiveModel {
        folder_id: Set(f.folder_id),
        name: Set(f.name.clone()),
        color: Set(f.color.clone()),
        icon: Set(f.icon.clone()),
        description: Set(f.description.clone()),
        last_modified: Set(f.last_modified.clone()),
        index_in_parent: Set(f.index_in_parent),
        parent_folder_id: Set(parent_id),
    });
    for child in &f.children {
        result.extend(flatten_domain_tree(child, Some(f.folder_id)));
    }
    result
}

#[async_trait]
impl FolderRepository for DbFolderRepository {
    async fn get_tree(&self) -> Result<Folder, common::AppError> {
        let all = folder::Entity::find().all(&self.db).await.map_err(db_err)?;

        if all.is_empty() {
            return Err(common::AppError::no_root_folder());
        }

        build_tree(all).ok_or_else(common::AppError::no_root_folder)
    }

    async fn save_tree(&self, folder: &Folder) -> Result<(), common::AppError> {
        // Delete all existing folders and re-insert
        folder::Entity::delete_many()
            .exec(&self.db)
            .await
            .map_err(db_err)?;

        let models = flatten_domain_tree(folder, None);
        for model in models {
            folder::Entity::insert(model)
                .exec(&self.db)
                .await
                .map_err(db_err)?;
        }

        Ok(())
    }
}
