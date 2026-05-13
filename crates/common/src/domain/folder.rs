#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Folder {
    #[serde(rename = "guid")]
    pub folder_id: uuid::Uuid,
    pub name: String,
    pub color: String,
    pub icon: String,
    pub description: String,
    #[serde(rename = "lastModified")]
    pub last_modified: String,
    #[serde(rename = "indexInParent")]
    pub index_in_parent: i32,
    #[serde(rename = "parentFolderId", skip_serializing_if = "Option::is_none")]
    pub parent_folder_id: Option<uuid::Uuid>,
    pub children: Vec<Folder>,
}
