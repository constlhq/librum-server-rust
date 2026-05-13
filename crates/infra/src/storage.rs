use async_trait::async_trait;
use common::config::StorageBackend;
use futures::StreamExt;
use object_store::ObjectStore;
use object_store::aws::AmazonS3Builder;
use object_store::local::LocalFileSystem;
use object_store::path::Path;
use std::sync::Arc;
use tokio_util::io::StreamReader;
use uuid::Uuid;

// ── Unified storage wrapper ──────────────────────────────────────────

/// Backend-agnostic storage. Wraps either local filesystem or S3
/// via the `object_store` crate.
#[derive(Clone)]
pub struct StorageEngine {
    store: Arc<dyn ObjectStore>,
    backend: StorageBackend,
    local_root: String,
}

impl StorageEngine {
    pub fn new(cfg: &common::AppConfig) -> Result<Self, Box<dyn std::error::Error>> {
        match cfg.storage_backend {
            StorageBackend::Local => {
                let store = LocalFileSystem::new_with_prefix(&cfg.storage_root)?;
                Ok(Self {
                    store: Arc::new(store),
                    backend: StorageBackend::Local,
                    local_root: cfg.storage_root.clone(),
                })
            }
            StorageBackend::S3 => {
                let endpoint = cfg.s3_endpoint.as_deref().unwrap_or("");
                let bucket = cfg.s3_bucket.as_deref().unwrap_or("librum");
                let region = cfg.s3_region.as_deref().unwrap_or("us-east-1");
                let access_key = cfg.s3_access_key_id.as_deref().unwrap_or("");
                let secret = cfg.s3_secret_access_key.as_deref().unwrap_or("");

                let mut builder = AmazonS3Builder::new()
                    .with_bucket_name(bucket)
                    .with_region(region)
                    .with_access_key_id(access_key)
                    .with_secret_access_key(secret);

                // Custom endpoint for MinIO and other S3-compatible services
                if !endpoint.is_empty() {
                    builder = builder.with_endpoint(endpoint);
                    // MinIO requires path-style addressing
                    builder = builder.with_allow_http(true);
                }

                let store = builder.build()?;
                Ok(Self {
                    store: Arc::new(store),
                    backend: StorageBackend::S3,
                    local_root: String::new(),
                })
            }
        }
    }

    pub fn backend(&self) -> &StorageBackend {
        &self.backend
    }

    /// Total storage — for S3 this isn't trivially computable, returns 0.
    pub async fn total_book_storage(&self) -> Result<i64, std::io::Error> {
        if matches!(self.backend, StorageBackend::Local) {
            let mut total: i64 = 0;
            let mut entries = tokio::fs::read_dir(format!("{}/books", self.local_root)).await?;
            while let Some(entry) = entries.next_entry().await? {
                if let Ok(meta) = entry.metadata().await {
                    total += meta.len() as i64;
                }
            }
            Ok(total)
        } else {
            Ok(0)
        }
    }

    // ── object_store path helpers ──────────────────────────────────

    fn book_key(guid: &Uuid) -> Path {
        Path::from(format!("books/{guid}"))
    }
    fn cover_key(guid: &Uuid) -> Path {
        Path::from(format!("covers/{guid}"))
    }
    fn pfp_key(email: &str) -> Path {
        Path::from(format!("profile_pictures/{email}"))
    }
}

// ── Traits ───────────────────────────────────────────────────────────

#[async_trait]
pub trait BookStorage: Send + Sync {
    async fn upload_book(
        &self,
        guid: &Uuid,
        reader: Box<dyn tokio::io::AsyncRead + Send + Unpin>,
    ) -> Result<(), std::io::Error>;
    async fn download_book(
        &self,
        guid: &Uuid,
    ) -> Result<(Box<dyn tokio::io::AsyncRead + Send + Unpin>, i64), std::io::Error>;
    async fn delete_book(&self, guid: &Uuid) -> Result<(), std::io::Error>;
    async fn book_size(&self, guid: &Uuid) -> Result<i64, std::io::Error>;
}

#[async_trait]
pub trait CoverStorage: Send + Sync {
    async fn upload_cover(&self, guid: &Uuid, data: &[u8]) -> Result<(), std::io::Error>;
    async fn download_cover(&self, guid: &Uuid) -> Result<Vec<u8>, std::io::Error>;
    async fn delete_cover(&self, guid: &Uuid) -> Result<(), std::io::Error>;
}

#[async_trait]
pub trait ProfilePictureStorage: Send + Sync {
    async fn upload_pfp(&self, email: &str, data: &[u8]) -> Result<(), std::io::Error>;
    async fn download_pfp(&self, email: &str) -> Result<Vec<u8>, std::io::Error>;
    async fn delete_pfp(&self, email: &str) -> Result<(), std::io::Error>;
}

// ── impls for StorageEngine ──────────────────────────────────────────

#[async_trait]
impl BookStorage for StorageEngine {
    async fn upload_book(
        &self,
        guid: &Uuid,
        mut reader: Box<dyn tokio::io::AsyncRead + Send + Unpin>,
    ) -> Result<(), std::io::Error> {
        let mut buf = Vec::new();
        tokio::io::copy(&mut reader, &mut buf).await?;
        let size = buf.len() as i64;
        self.store
            .put(&Self::book_key(guid), bytes::Bytes::from(buf).into())
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        tracing::info!(%guid, size, "book uploaded");
        Ok(())
    }

    async fn download_book(
        &self,
        guid: &Uuid,
    ) -> Result<(Box<dyn tokio::io::AsyncRead + Send + Unpin>, i64), std::io::Error> {
        let result = self
            .store
            .get(&Self::book_key(guid))
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string()))?;
        let size = result.meta.size as i64;
        let stream = result.into_stream();
        // Convert object_store Bytes stream to AsyncRead via StreamReader
        let async_read =
            StreamReader::new(stream.map(|r: Result<bytes::Bytes, object_store::Error>| {
                r.map_err(|e: object_store::Error| {
                    std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
                })
            }));
        Ok((Box::new(async_read), size))
    }

    async fn delete_book(&self, guid: &Uuid) -> Result<(), std::io::Error> {
        self.store
            .delete(&Self::book_key(guid))
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        Ok(())
    }

    async fn book_size(&self, guid: &Uuid) -> Result<i64, std::io::Error> {
        let meta = self
            .store
            .head(&Self::book_key(guid))
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string()))?;
        Ok(meta.size as i64)
    }
}

#[async_trait]
impl CoverStorage for StorageEngine {
    async fn upload_cover(&self, guid: &Uuid, data: &[u8]) -> Result<(), std::io::Error> {
        self.store
            .put(
                &Self::cover_key(guid),
                bytes::Bytes::from(data.to_vec()).into(),
            )
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        Ok(())
    }

    async fn download_cover(&self, guid: &Uuid) -> Result<Vec<u8>, std::io::Error> {
        let result = self
            .store
            .get(&Self::cover_key(guid))
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string()))?;
        let bytes = result
            .bytes()
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        Ok(bytes.to_vec())
    }

    async fn delete_cover(&self, guid: &Uuid) -> Result<(), std::io::Error> {
        self.store
            .delete(&Self::cover_key(guid))
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        Ok(())
    }
}

#[async_trait]
impl ProfilePictureStorage for StorageEngine {
    async fn upload_pfp(&self, email: &str, data: &[u8]) -> Result<(), std::io::Error> {
        self.store
            .put(
                &Self::pfp_key(email),
                bytes::Bytes::from(data.to_vec()).into(),
            )
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        Ok(())
    }

    async fn download_pfp(&self, email: &str) -> Result<Vec<u8>, std::io::Error> {
        let result = self
            .store
            .get(&Self::pfp_key(email))
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string()))?;
        let bytes = result
            .bytes()
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        Ok(bytes.to_vec())
    }

    async fn delete_pfp(&self, email: &str) -> Result<(), std::io::Error> {
        self.store
            .delete(&Self::pfp_key(email))
            .await
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        Ok(())
    }
}
