use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The client sends a full book JSON object for create/update.
/// We deserialize into common::domain::Book directly in the route handler,
/// but provide typed wrappers for delete and other specific operations.
#[derive(Debug, Deserialize)]
pub struct BookRequest {
    #[serde(rename = "guid")]
    pub book_id: Uuid,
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
    #[serde(default)]
    pub tags: Vec<crate::dto::TagRequest>,
    #[serde(default)]
    pub highlights: Vec<HighlightIn>,
    #[serde(default)]
    pub bookmarks: Vec<BookmarkIn>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HighlightIn {
    #[serde(rename = "guid")]
    pub highlight_id: Uuid,
    pub color: String,
    #[serde(rename = "pageNumber")]
    pub page_number: i32,
    #[serde(default)]
    pub rects: Vec<RectFIn>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RectFIn {
    #[serde(rename = "guid")]
    pub rect_f_id: Uuid,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BookmarkIn {
    #[serde(rename = "guid")]
    pub bookmark_id: Uuid,
    pub name: String,
    #[serde(rename = "pageNumber")]
    pub page_number: i32,
    #[serde(rename = "yOffset")]
    pub y_offset: f32,
}

#[derive(Debug, Deserialize)]
pub struct DeleteBooksRequest(Vec<Uuid>);

impl DeleteBooksRequest {
    pub fn into_inner(self) -> Vec<Uuid> {
        self.0
    }
}
