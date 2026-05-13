#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Tag {
    #[serde(rename = "guid")]
    pub tag_id: uuid::Uuid,
    pub name: String,
    #[serde(skip_serializing, default)]
    pub creation_date: chrono::DateTime<chrono::Utc>,
    #[serde(skip_serializing, default)]
    pub user_id: Option<uuid::Uuid>,
}
