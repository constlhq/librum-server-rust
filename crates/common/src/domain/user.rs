#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct User {
    pub id: uuid::Uuid,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub name: String,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(rename = "emailConfirmed")]
    pub email_confirmed: bool,
    pub role: String,
    #[serde(rename = "accountCreation")]
    pub account_creation: chrono::DateTime<chrono::Utc>,
    #[serde(rename = "aiExplanationRequestsMadeToday")]
    pub ai_explanation_requests_made_today: i32,
    #[serde(rename = "translationRequestsMadeToday")]
    pub translation_requests_made_today: i32,
    #[serde(rename = "rootFolderId")]
    pub root_folder_id: Option<uuid::Uuid>,
    #[serde(rename = "hasProfilePicture")]
    pub has_profile_picture: bool,
    #[serde(rename = "profilePictureLastUpdated")]
    pub profile_picture_last_updated: chrono::DateTime<chrono::Utc>,
    #[serde(rename = "usedBookStorage")]
    pub used_book_storage: i64,
    #[serde(rename = "bookStorageLimit")]
    pub book_storage_limit: i64,
    #[serde(rename = "accountLastDowngraded")]
    pub account_last_downgraded: chrono::DateTime<chrono::Utc>,

    #[serde(default)]
    pub tags: Vec<super::Tag>,
}
