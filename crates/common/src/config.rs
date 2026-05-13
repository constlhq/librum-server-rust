use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StorageBackend {
    Local,
    S3,
}

impl Default for StorageBackend {
    fn default() -> Self {
        Self::Local
    }
}

impl std::fmt::Display for StorageBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Local => write!(f, "local"),
            Self::S3 => write!(f, "s3"),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_mode")]
    pub mode: String,

    // Database
    #[serde(default = "default_db_host")]
    pub db_host: String,
    #[serde(default = "default_db_port")]
    pub db_port: u16,
    pub db_name: String,
    pub db_user: String,
    pub db_password: String,

    // JWT
    #[serde(default = "default_jwt_key")]
    pub jwt_key: String,
    #[serde(default = "default_jwt_issuer")]
    pub jwt_issuer: String,

    // Storage
    #[serde(default = "default_storage_backend")]
    pub storage_backend: StorageBackend,
    #[serde(default = "default_storage_root")]
    pub storage_root: String,

    // S3 config (used when storage_backend = "s3")
    pub s3_endpoint: Option<String>,
    pub s3_bucket: Option<String>,
    pub s3_region: Option<String>,
    pub s3_access_key_id: Option<String>,
    pub s3_secret_access_key: Option<String>,

    #[serde(default = "default_book_storage_limit")]
    pub book_storage_limit: i64,

    // SMTP
    pub smtp_endpoint: Option<String>,
    pub smtp_username: Option<String>,
    pub smtp_password: Option<String>,
    pub smtp_mail_from: Option<String>,

    // Admin seed
    pub admin_email: Option<String>,
    pub admin_password: Option<String>,

    // Optional AI keys
    pub openai_token: Option<String>,
    pub deepl_token: Option<String>,

    // TLS / HTTPS — both cert and key must be set to enable
    pub tls_cert_path: Option<String>,
    pub tls_key_path: Option<String>,

    // GitHub token for version check
    pub git_access_token: Option<String>,
}

impl AppConfig {
    /// Returns true when both TLS cert and key are configured.
    pub fn https_enabled(&self) -> bool {
        self.tls_cert_path.is_some() && self.tls_key_path.is_some()
    }
}

fn default_mode() -> String {
    "selfhosted".into()
}
fn default_db_host() -> String {
    "localhost".into()
}
fn default_db_port() -> u16 {
    5432
}
fn default_jwt_key() -> String {
    "change-me-in-production-use-a-long-random-secret".into()
}
fn default_jwt_issuer() -> String {
    "librum-api".into()
}
fn default_storage_backend() -> StorageBackend {
    StorageBackend::Local
}
fn default_storage_root() -> String {
    "./librum_storage".into()
}
fn default_book_storage_limit() -> i64 {
    1_073_741_824 // 1 GB
}

impl AppConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let _ = dotenvy::dotenv();

        let settings = config_crate::Config::builder()
            .set_default("mode", "selfhosted")?
            .set_default("db_host", "localhost")?
            .set_default("db_port", 5432)?
            .set_default(
                "jwt_key",
                "change-me-in-production-use-a-long-random-secret",
            )?
            .set_default("jwt_issuer", "librum-api")?
            .set_default("storage_backend", "local")?
            .set_default("storage_root", "./librum_storage")?
            .set_default("book_storage_limit", 1_073_741_824_i64)?
            .add_source(
                config_crate::Environment::default()
                    .prefix("LIBRUM")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?;

        let cfg: AppConfig = settings.try_deserialize()?;

        // Ensure local storage directories exist (only when using local backend)
        if matches!(cfg.storage_backend, StorageBackend::Local) {
            std::fs::create_dir_all(format!("{}/books", cfg.storage_root)).ok();
            std::fs::create_dir_all(format!("{}/covers", cfg.storage_root)).ok();
            std::fs::create_dir_all(format!("{}/profile_pictures", cfg.storage_root)).ok();
        }

        Ok(cfg)
    }

    pub fn database_url(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.db_user, self.db_password, self.db_host, self.db_port, self.db_name
        )
    }
}
