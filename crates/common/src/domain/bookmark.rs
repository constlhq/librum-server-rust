#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Bookmark {
    #[serde(rename = "guid")]
    pub bookmark_id: uuid::Uuid,
    pub name: String,
    #[serde(rename = "pageNumber")]
    pub page_number: i32,
    #[serde(rename = "yOffset")]
    pub y_offset: f32,
    #[serde(skip_serializing, default)]
    pub book_id: Option<uuid::Uuid>,
}
