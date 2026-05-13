mod bookmark;
mod folder;
mod highlight;
mod rect_f;
mod tag;
mod user;

pub use bookmark::Bookmark;
pub use folder::Folder;
pub use highlight::Highlight;
pub use rect_f::RectF;
pub use tag::Tag;
pub use user::User;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Book {
    #[serde(rename = "guid")]
    pub book_id: uuid::Uuid,
    pub title: String,
    #[serde(rename = "pageCount")]
    pub page_count: i32,
    #[serde(rename = "currentPage")]
    pub current_page: i32,
    pub format: String,
    #[serde(default)]
    pub extension: String,
    #[serde(default)]
    pub language: String,
    #[serde(rename = "documentSize")]
    pub document_size: String,
    #[serde(default, rename = "pagesSize")]
    pub pages_size: String,
    #[serde(default)]
    pub creator: String,
    #[serde(default)]
    pub authors: String,
    #[serde(default, rename = "creationDate")]
    pub creation_date: String,
    #[serde(rename = "addedToLibrary")]
    pub added_to_library: String,
    #[serde(default, rename = "lastOpened")]
    pub last_opened: String,
    #[serde(rename = "lastModified")]
    pub last_modified: String,
    #[serde(rename = "coverLastModified")]
    pub cover_last_modified: String,
    #[serde(default, rename = "coverSize")]
    pub cover_size: i64,
    #[serde(default, rename = "hasCover")]
    pub has_cover: bool,
    #[serde(default, rename = "projectGutenbergId")]
    pub project_gutenberg_id: i32,
    #[serde(default, rename = "colorTheme")]
    pub color_theme: String,
    #[serde(default, rename = "fileHash")]
    pub file_hash: String,
    #[serde(default, rename = "parentFolderId")]
    pub parent_folder_id: String,
    #[serde(skip)]
    pub user_id: uuid::Uuid,
    #[serde(default)]
    pub tags: Vec<Tag>,
    #[serde(default)]
    pub highlights: Vec<Highlight>,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
}
