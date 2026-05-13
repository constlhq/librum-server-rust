#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Highlight {
    #[serde(rename = "guid")]
    pub highlight_id: uuid::Uuid,
    pub color: String,
    #[serde(rename = "pageNumber")]
    pub page_number: i32,
    pub rects: Vec<super::RectF>,
    #[serde(skip_serializing, default)]
    pub book_id: Option<uuid::Uuid>,
}
