use crate::db_err;
use async_trait::async_trait;
use common::domain::{Book, Bookmark, Highlight, RectF};
use common::repo::BookRepository;
use sea_orm::*;
use uuid::Uuid;

use super::super::entities::{self, book, bookmark, highlight, rect_f};

pub struct DbBookRepository {
    db: DatabaseConnection,
}

impl DbBookRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn book_model_to_domain(b: book::Model) -> Book {
    Book {
        book_id: b.book_id,
        title: b.title,
        page_count: b.page_count,
        current_page: b.current_page,
        format: b.format,
        extension: b.extension,
        language: b.language,
        document_size: b.document_size,
        pages_size: b.pages_size,
        creator: b.creator,
        authors: b.authors,
        creation_date: b.creation_date,
        added_to_library: b.added_to_library,
        last_opened: b.last_opened,
        last_modified: b.last_modified,
        cover_last_modified: b.cover_last_modified,
        cover_size: b.cover_size,
        has_cover: b.has_cover,
        project_gutenberg_id: b.project_gutenberg_id,
        color_theme: b.color_theme,
        file_hash: b.file_hash,
        parent_folder_id: b.parent_folder_id,
        user_id: b.user_id,
        tags: Vec::new(),
        highlights: Vec::new(),
        bookmarks: Vec::new(),
    }
}

#[async_trait]
impl BookRepository for DbBookRepository {
    async fn create(&self, user_id: &Uuid, book: &Book) -> Result<(), common::AppError> {
        let model = book::ActiveModel {
            book_id: Set(book.book_id),
            title: Set(book.title.clone()),
            page_count: Set(book.page_count),
            current_page: Set(book.current_page),
            format: Set(book.format.clone()),
            extension: Set(book.extension.clone()),
            language: Set(book.language.clone()),
            document_size: Set(book.document_size.clone()),
            pages_size: Set(book.pages_size.clone()),
            creator: Set(book.creator.clone()),
            authors: Set(book.authors.clone()),
            creation_date: Set(book.creation_date.clone()),
            added_to_library: Set(book.added_to_library.clone()),
            last_opened: Set(book.last_opened.clone()),
            last_modified: Set(book.last_modified.clone()),
            cover_last_modified: Set(book.cover_last_modified.clone()),
            cover_size: Set(book.cover_size),
            has_cover: Set(book.has_cover),
            project_gutenberg_id: Set(book.project_gutenberg_id),
            color_theme: Set(book.color_theme.clone()),
            file_hash: Set(book.file_hash.clone()),
            parent_folder_id: Set(book.parent_folder_id.clone()),
            user_id: Set(*user_id),
        };
        book::Entity::insert(model)
            .exec(&self.db)
            .await
            .map_err(db_err)?;

        // Insert tags, highlights, and bookmarks
        self.sync_relations(book).await?;

        Ok(())
    }

    async fn find_by_user(&self, user_id: &Uuid) -> Result<Vec<Book>, common::AppError> {
        let books = book::Entity::find()
            .filter(book::Column::UserId.eq(*user_id))
            .all(&self.db)
            .await
            .map_err(db_err)?;

        let mut result = Vec::new();
        for b in books {
            let mut domain_book = book_model_to_domain(b);
            let book_id = domain_book.book_id;

            // Load highlights with rects
            domain_book.highlights = self.load_highlights(&book_id).await?;
            // Load bookmarks
            domain_book.bookmarks = self.load_bookmarks(&book_id).await?;
            // Load tags via junction table
            domain_book.tags = self.load_tags(&book_id).await?;

            result.push(domain_book);
        }
        Ok(result)
    }

    async fn update(&self, user_id: &Uuid, book: &Book) -> Result<(), common::AppError> {
        let existing = book::Entity::find_by_id(book.book_id)
            .filter(book::Column::UserId.eq(*user_id))
            .one(&self.db)
            .await
            .map_err(db_err)?
            .ok_or_else(common::AppError::no_book_with_id)?;

        let mut model: book::ActiveModel = existing.into();
        model.title = Set(book.title.clone());
        model.page_count = Set(book.page_count);
        model.current_page = Set(book.current_page);
        model.format = Set(book.format.clone());
        model.extension = Set(book.extension.clone());
        model.language = Set(book.language.clone());
        model.document_size = Set(book.document_size.clone());
        model.pages_size = Set(book.pages_size.clone());
        model.creator = Set(book.creator.clone());
        model.authors = Set(book.authors.clone());
        model.creation_date = Set(book.creation_date.clone());
        model.added_to_library = Set(book.added_to_library.clone());
        model.last_opened = Set(book.last_opened.clone());
        model.last_modified = Set(book.last_modified.clone());
        model.cover_last_modified = Set(book.cover_last_modified.clone());
        model.cover_size = Set(book.cover_size);
        model.has_cover = Set(book.has_cover);
        model.project_gutenberg_id = Set(book.project_gutenberg_id);
        model.color_theme = Set(book.color_theme.clone());
        model.file_hash = Set(book.file_hash.clone());
        model.parent_folder_id = Set(book.parent_folder_id.clone());
        model.update(&self.db).await.map_err(db_err)?;

        self.sync_relations(book).await?;
        Ok(())
    }

    async fn delete(&self, user_id: &Uuid, book_ids: &[Uuid]) -> Result<(), common::AppError> {
        for id in book_ids {
            book::Entity::delete_by_id(*id)
                .filter(book::Column::UserId.eq(*user_id))
                .exec(&self.db)
                .await
                .map_err(db_err)?;
        }
        Ok(())
    }

    async fn find_by_id(
        &self,
        user_id: &Uuid,
        book_id: &Uuid,
    ) -> Result<Option<Book>, common::AppError> {
        let b = book::Entity::find_by_id(*book_id)
            .filter(book::Column::UserId.eq(*user_id))
            .one(&self.db)
            .await
            .map_err(db_err)?;
        match b {
            Some(b) => {
                let mut domain_book = book_model_to_domain(b);
                domain_book.highlights = self.load_highlights(book_id).await?;
                domain_book.bookmarks = self.load_bookmarks(book_id).await?;
                domain_book.tags = self.load_tags(book_id).await?;
                Ok(Some(domain_book))
            }
            None => Ok(None),
        }
    }
}

// ─── Private helpers ──────────────────────────────────────────────────

impl DbBookRepository {
    async fn sync_relations(&self, book: &Book) -> Result<(), common::AppError> {
        // Delete existing relations
        let book_id = book.book_id;

        // Delete existing highlights/rects/bookmarks (CASCADE handles rects)
        highlight::Entity::delete_many()
            .filter(highlight::Column::BookId.eq(book_id))
            .exec(&self.db)
            .await
            .map_err(db_err)?;
        bookmark::Entity::delete_many()
            .filter(bookmark::Column::BookId.eq(book_id))
            .exec(&self.db)
            .await
            .map_err(db_err)?;

        // Delete book-tag links
        entities::book_tag::Entity::delete_many()
            .filter(entities::book_tag::Column::BookId.eq(book_id))
            .exec(&self.db)
            .await
            .map_err(db_err)?;

        // Re-insert highlights
        for h in &book.highlights {
            let h_model = highlight::ActiveModel {
                highlight_id: Set(h.highlight_id),
                color: Set(h.color.clone()),
                page_number: Set(h.page_number),
                book_id: Set(book_id),
            };
            highlight::Entity::insert(h_model)
                .exec(&self.db)
                .await
                .map_err(db_err)?;

            // Insert rects
            for r in &h.rects {
                let r_model = rect_f::ActiveModel {
                    rect_f_id: Set(r.rect_f_id),
                    x: Set(r.x),
                    y: Set(r.y),
                    width: Set(r.width),
                    height: Set(r.height),
                    highlight_id: Set(h.highlight_id),
                };
                rect_f::Entity::insert(r_model)
                    .exec(&self.db)
                    .await
                    .map_err(db_err)?;
            }
        }

        // Re-insert bookmarks
        for bm in &book.bookmarks {
            let bm_model = bookmark::ActiveModel {
                bookmark_id: Set(bm.bookmark_id),
                name: Set(bm.name.clone()),
                page_number: Set(bm.page_number),
                y_offset: Set(bm.y_offset),
                book_id: Set(book_id),
            };
            bookmark::Entity::insert(bm_model)
                .exec(&self.db)
                .await
                .map_err(db_err)?;
        }

        // Re-insert book-tag links
        for t in &book.tags {
            let bt_model = entities::book_tag::ActiveModel {
                book_id: Set(book_id),
                tag_id: Set(t.tag_id),
            };
            entities::book_tag::Entity::insert(bt_model)
                .exec(&self.db)
                .await
                .map_err(db_err)?;
        }

        Ok(())
    }

    async fn load_highlights(&self, book_id: &Uuid) -> Result<Vec<Highlight>, common::AppError> {
        let highlights = highlight::Entity::find()
            .filter(highlight::Column::BookId.eq(*book_id))
            .all(&self.db)
            .await
            .map_err(db_err)?;

        let mut result = Vec::new();
        for h in highlights {
            let rects = rect_f::Entity::find()
                .filter(rect_f::Column::HighlightId.eq(h.highlight_id))
                .all(&self.db)
                .await
                .map_err(db_err)?;

            let domain_rects: Vec<RectF> = rects
                .into_iter()
                .map(|r| RectF {
                    rect_f_id: r.rect_f_id,
                    x: r.x,
                    y: r.y,
                    width: r.width,
                    height: r.height,
                    highlight_id: Some(h.highlight_id),
                })
                .collect();

            result.push(Highlight {
                highlight_id: h.highlight_id,
                color: h.color,
                page_number: h.page_number,
                rects: domain_rects,
                book_id: Some(*book_id),
            });
        }
        Ok(result)
    }

    async fn load_bookmarks(&self, book_id: &Uuid) -> Result<Vec<Bookmark>, common::AppError> {
        let bookmarks = bookmark::Entity::find()
            .filter(bookmark::Column::BookId.eq(*book_id))
            .all(&self.db)
            .await
            .map_err(db_err)?;

        Ok(bookmarks
            .into_iter()
            .map(|b| Bookmark {
                bookmark_id: b.bookmark_id,
                name: b.name,
                page_number: b.page_number,
                y_offset: b.y_offset,
                book_id: Some(*book_id),
            })
            .collect())
    }

    async fn load_tags(
        &self,
        book_id: &Uuid,
    ) -> Result<Vec<common::domain::Tag>, common::AppError> {
        use entities::{book_tag, tag};

        let tag_ids: Vec<Uuid> = book_tag::Entity::find()
            .filter(book_tag::Column::BookId.eq(*book_id))
            .all(&self.db)
            .await
            .map_err(db_err)?
            .into_iter()
            .map(|bt| bt.tag_id)
            .collect();

        if tag_ids.is_empty() {
            return Ok(Vec::new());
        }

        let tags = tag::Entity::find()
            .filter(tag::Column::TagId.is_in(tag_ids))
            .all(&self.db)
            .await
            .map_err(db_err)?;

        Ok(tags
            .into_iter()
            .map(|t| common::domain::Tag {
                tag_id: t.tag_id,
                name: t.name,
                creation_date: t.creation_date,
                user_id: Some(t.user_id),
            })
            .collect())
    }
}
