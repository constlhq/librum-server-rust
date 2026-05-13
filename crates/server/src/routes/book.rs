use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::StatusCode,
    response::Response,
    routing::{delete, get, post, put},
};
use infra::CoverStorage;
use infra::middleware::AuthUser;
use services::BookService;
use std::sync::Arc;
use tokio_util::io::ReaderStream;
use uuid::Uuid;

pub fn routes(book_service: Arc<BookService>) -> Router {
    // Metadata routes — default 2MB body limit is fine
    let metadata = Router::new()
        .route("/book", get(get_books))
        .route("/book", post(create_book))
        .route("/book", put(update_book))
        .route("/book", delete(delete_books))
        .with_state(book_service.clone());

    // Upload routes — need higher body limit for large files (300MB)
    let uploads = Router::new()
        .route("/book/bookData/{uuid}", post(upload_book_data))
        .route("/book/bookData/{uuid}", get(download_book_data))
        .route("/book/cover/{uuid}", post(upload_cover))
        .route("/book/cover/{uuid}", get(get_cover))
        .route("/book/cover/{uuid}", delete(delete_cover))
        .layer(DefaultBodyLimit::max(300 * 1024 * 1024))
        .with_state(book_service);

    metadata.merge(uploads)
}

async fn get_books(
    auth: AuthUser,
    State(svc): State<Arc<BookService>>,
) -> Result<Json<Vec<common::domain::Book>>, common::AppError> {
    Ok(Json(svc.get_books_by_email(auth.email()).await?))
}

async fn create_book(
    auth: AuthUser,
    State(svc): State<Arc<BookService>>,
    Json(book): Json<common::domain::Book>,
) -> Result<(StatusCode, ()), common::AppError> {
    svc.create_book_by_email(auth.email(), &book).await?;
    Ok((StatusCode::CREATED, ()))
}

async fn update_book(
    auth: AuthUser,
    State(svc): State<Arc<BookService>>,
    Json(book): Json<common::domain::Book>,
) -> Result<StatusCode, common::AppError> {
    svc.update_book_by_email(auth.email(), &book).await?;
    Ok(StatusCode::OK)
}

async fn delete_books(
    auth: AuthUser,
    State(svc): State<Arc<BookService>>,
    Json(ids): Json<Vec<Uuid>>,
) -> Result<StatusCode, common::AppError> {
    svc.delete_books_by_email(auth.email(), &ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn upload_book_data(
    auth: AuthUser,
    Path(uuid): Path<Uuid>,
    State(svc): State<Arc<BookService>>,
    mut multipart: Multipart,
) -> Result<StatusCode, common::AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| common::AppError::Internal(e.to_string()))?
    {
        if field.name().unwrap_or("") == "file" {
            let data = field
                .bytes()
                .await
                .map_err(|e| common::AppError::Internal(e.to_string()))?;
            let reader: Box<dyn tokio::io::AsyncRead + Send + Unpin> =
                Box::new(std::io::Cursor::new(data));
            svc.upload_book_file_by_email(auth.email(), &uuid, reader)
                .await?;
            return Ok(StatusCode::OK);
        }
    }
    Err(common::AppError::invalid_data("No file field in multipart"))
}

async fn download_book_data(
    auth: AuthUser,
    Path(uuid): Path<Uuid>,
    State(svc): State<Arc<BookService>>,
) -> Result<Response, common::AppError> {
    let (file, _size, extension) = svc.download_book_file_by_email(auth.email(), &uuid).await?;
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/octet-stream")
        .header("Extension", extension)
        .body(body)
        .unwrap())
}

async fn upload_cover(
    _auth: AuthUser,
    Path(uuid): Path<Uuid>,
    State(svc): State<Arc<BookService>>,
    mut multipart: Multipart,
) -> Result<StatusCode, common::AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| common::AppError::Internal(e.to_string()))?
    {
        if field.name().unwrap_or("") == "image" {
            let data = field
                .bytes()
                .await
                .map_err(|e| common::AppError::Internal(e.to_string()))?;
            svc.storage_ref()
                .upload_cover(&uuid, &data)
                .await
                .map_err(|e| common::AppError::Internal(e.to_string()))?;
            return Ok(StatusCode::OK);
        }
    }
    Err(common::AppError::invalid_data(
        "No image field in multipart",
    ))
}

async fn get_cover(
    auth: AuthUser,
    Path(uuid): Path<Uuid>,
    State(svc): State<Arc<BookService>>,
) -> Result<Response, common::AppError> {
    svc.get_book_by_email(auth.email(), &uuid)
        .await?
        .ok_or_else(common::AppError::no_book_with_id)?;
    let data = svc
        .storage_ref()
        .download_cover(&uuid)
        .await
        .map_err(|_| common::AppError::no_book_with_id())?;
    Ok(Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "image/png")
        .body(Body::from(data))
        .unwrap())
}

async fn delete_cover(
    auth: AuthUser,
    Path(uuid): Path<Uuid>,
    State(svc): State<Arc<BookService>>,
) -> Result<StatusCode, common::AppError> {
    svc.get_book_by_email(auth.email(), &uuid)
        .await?
        .ok_or_else(common::AppError::no_book_with_id)?;
    svc.storage_ref()
        .delete_cover(&uuid)
        .await
        .map_err(|e| common::AppError::Internal(e.to_string()))?;
    Ok(StatusCode::OK)
}
