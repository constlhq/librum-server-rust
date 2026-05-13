use common::AppConfig;
use server::build_app;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cfg = AppConfig::load()?;
    tracing::info!("Starting librum-server-rust in {} mode", cfg.mode);
    tracing::info!("Database: {}:{}", cfg.db_host, cfg.db_port);
    tracing::info!("Storage: {}", cfg.storage_backend);

    let app = build_app(cfg.clone()).await?;

    if cfg.https_enabled() {
        let cert = cfg.tls_cert_path.as_ref().unwrap();
        let key = cfg.tls_key_path.as_ref().unwrap();
        tracing::info!("TLS enabled, loading cert={cert}, key={key}");

        let tls_config =
            axum_server::tls_rustls::RustlsConfig::from_pem_file(cert.to_owned(), key.to_owned())
                .await?;

        // HTTP on 5000 (spawn background task)
        let http_app = app.clone();
        tokio::spawn(async move {
            let listener = tokio::net::TcpListener::bind("0.0.0.0:5000")
                .await
                .expect("HTTP bind");
            tracing::info!("HTTP listening on 0.0.0.0:5000");
            axum::serve(listener, http_app).await.expect("HTTP server");
        });

        // HTTPS on 5001 (main task)
        tracing::info!("HTTPS listening on 0.0.0.0:5001");
        axum_server::bind_rustls("0.0.0.0:5001".parse()?, tls_config)
            .serve(app.into_make_service())
            .await?;
    } else {
        tracing::info!("TLS not configured, HTTP only");
        let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await?;
        tracing::info!("HTTP listening on 0.0.0.0:5000");
        axum::serve(listener, app).await?;
    }

    Ok(())
}
