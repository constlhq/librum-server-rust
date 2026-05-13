use sea_orm::ConnectionTrait;

const MIGRATION_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS "user" (
    id              UUID PRIMARY KEY,
    email           VARCHAR(60) NOT NULL UNIQUE,
    password_hash   VARCHAR(255) NOT NULL,
    name            VARCHAR(150) NOT NULL DEFAULT '',
    email_confirmed BOOLEAN NOT NULL DEFAULT FALSE,
    account_creation TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ai_explanation_requests_made_today INTEGER NOT NULL DEFAULT 0,
    translation_requests_made_today INTEGER NOT NULL DEFAULT 0,
    root_folder_id  UUID,
    has_profile_picture BOOLEAN NOT NULL DEFAULT FALSE,
    profile_picture_last_updated TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    used_book_storage BIGINT NOT NULL DEFAULT 0,
    book_storage_limit BIGINT NOT NULL DEFAULT 536870912,
    account_last_downgraded TIMESTAMPTZ NOT NULL DEFAULT '9999-12-31T23:59:59Z',
    role VARCHAR(20) NOT NULL DEFAULT 'Basic'
);

CREATE TABLE IF NOT EXISTS book (
    book_id             UUID PRIMARY KEY,
    title               VARCHAR(2000) NOT NULL,
    page_count          INTEGER NOT NULL CHECK (page_count >= 0),
    current_page        INTEGER NOT NULL CHECK (current_page >= 0),
    format              VARCHAR(100) NOT NULL,
    extension           VARCHAR(500) NOT NULL DEFAULT '',
    language            VARCHAR(100) NOT NULL DEFAULT '',
    document_size       VARCHAR(60) NOT NULL,
    pages_size          VARCHAR(600) NOT NULL DEFAULT '',
    creator             VARCHAR(2000) NOT NULL DEFAULT '',
    authors             VARCHAR(2000) NOT NULL DEFAULT '',
    creation_date       VARCHAR(140) NOT NULL DEFAULT '',
    added_to_library    VARCHAR(100) NOT NULL,
    last_opened         VARCHAR(100) NOT NULL DEFAULT '',
    last_modified       VARCHAR(100) NOT NULL,
    cover_last_modified VARCHAR(100) NOT NULL,
    cover_size          BIGINT NOT NULL DEFAULT 0,
    has_cover           BOOLEAN NOT NULL DEFAULT FALSE,
    project_gutenberg_id INTEGER NOT NULL DEFAULT 0,
    color_theme         VARCHAR(100) NOT NULL DEFAULT 'Normal',
    file_hash           VARCHAR(2000) NOT NULL DEFAULT '',
    parent_folder_id    VARCHAR(200) NOT NULL DEFAULT '',
    user_id             UUID NOT NULL REFERENCES "user"(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_book_user_id ON book(user_id);

CREATE TABLE IF NOT EXISTS tag (
    tag_id          UUID PRIMARY KEY,
    name            VARCHAR(5000) NOT NULL,
    creation_date   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    user_id         UUID NOT NULL REFERENCES "user"(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_tag_user_id ON tag(user_id);

CREATE TABLE IF NOT EXISTS book_tag (
    book_id UUID NOT NULL REFERENCES book(book_id) ON DELETE CASCADE,
    tag_id  UUID NOT NULL REFERENCES tag(tag_id) ON DELETE CASCADE,
    PRIMARY KEY (book_id, tag_id)
);

CREATE TABLE IF NOT EXISTS highlight (
    highlight_id UUID PRIMARY KEY,
    color        VARCHAR(500) NOT NULL,
    page_number  INTEGER NOT NULL,
    book_id      UUID NOT NULL REFERENCES book(book_id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_highlight_book_id ON highlight(book_id);

CREATE TABLE IF NOT EXISTS rect_f (
    rect_f_id    UUID PRIMARY KEY,
    x            REAL NOT NULL,
    y            REAL NOT NULL,
    width        REAL NOT NULL,
    height       REAL NOT NULL,
    highlight_id UUID NOT NULL REFERENCES highlight(highlight_id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_rect_f_highlight_id ON rect_f(highlight_id);

CREATE TABLE IF NOT EXISTS bookmark (
    bookmark_id UUID PRIMARY KEY,
    name        VARCHAR(5000) NOT NULL,
    page_number INTEGER NOT NULL,
    y_offset    REAL NOT NULL,
    book_id     UUID NOT NULL REFERENCES book(book_id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_bookmark_book_id ON bookmark(book_id);

CREATE TABLE IF NOT EXISTS folder (
    folder_id       UUID PRIMARY KEY,
    name            VARCHAR(5000) NOT NULL,
    color           VARCHAR(500) NOT NULL DEFAULT '#FFFFFF',
    icon            VARCHAR(500) NOT NULL DEFAULT 'folder',
    description     VARCHAR(10000) NOT NULL DEFAULT '',
    last_modified   VARCHAR(500) NOT NULL DEFAULT '',
    index_in_parent INTEGER NOT NULL DEFAULT 0,
    parent_folder_id UUID REFERENCES folder(folder_id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_folder_parent ON folder(parent_folder_id);

CREATE TABLE IF NOT EXISTS email_token (
    id          UUID PRIMARY KEY,
    user_id     UUID NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
    token       VARCHAR(255) NOT NULL,
    token_type  VARCHAR(50) NOT NULL,
    expires_at  TIMESTAMPTZ NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    used        BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE INDEX IF NOT EXISTS idx_email_token_user_id ON email_token(user_id);
CREATE INDEX IF NOT EXISTS idx_email_token_token ON email_token(token);
"#;

pub async fn run_migrations<C>(db: &C) -> Result<(), sea_orm::DbErr>
where
    C: ConnectionTrait,
{
    // Execute the migration SQL
    for statement in MIGRATION_SQL.split(';') {
        let stmt = statement.trim();
        if stmt.is_empty() {
            continue;
        }
        db.execute_unprepared(stmt).await?;
    }
    tracing::info!("Database migrations completed");
    Ok(())
}
