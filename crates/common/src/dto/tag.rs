use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct TagRequest {
    #[serde(rename = "guid")]
    pub tag_id: Uuid,
    pub name: String,
}
