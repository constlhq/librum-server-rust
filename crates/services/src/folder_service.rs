use common::repo::FolderRepository;
use std::sync::Arc;

pub struct FolderService {
    folder_repo: Arc<dyn FolderRepository>,
}

impl FolderService {
    pub fn new(folder_repo: Arc<dyn FolderRepository>) -> Self {
        Self { folder_repo }
    }

    pub async fn get_tree(&self) -> Result<common::domain::Folder, common::AppError> {
        self.folder_repo.get_tree().await
    }

    pub async fn update_tree(
        &self,
        folder: &common::domain::Folder,
    ) -> Result<(), common::AppError> {
        self.folder_repo.save_tree(folder).await
    }
}
