#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RectF {
    #[serde(rename = "guid")]
    pub rect_f_id: uuid::Uuid,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(skip_serializing, default)]
    pub highlight_id: Option<uuid::Uuid>,
}
