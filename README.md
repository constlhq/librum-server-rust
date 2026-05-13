[中文文档](README-CN.md) | English Doc

# Librum Server — Rust Edition

A **self-hosted backend** for [Librum Reader](https://github.com/Librum-Reader/Librum), rewritten in Rust. Fully API-compatible with the official Librum desktop/mobile clients.

## Why a rewrite?

The [official Librum-Server](https://github.com/Librum-Reader/Librum-Server) (C# / ASP.NET Core 8.0) has not been updated for self-hosted usage in a long time. The self-hosting path is broken:

- Pomelo MySQL EF Core provider compatibility issues
- Large Docker image (~200 MB) and high memory footprint (~250 MB idle)
- Dual-mode Azure cloud + self-host architecture adds complexity and untested code paths

This Rust rewrite addresses all of that:

| | Original C# | Rust |
|---|---|---|
| Docker image | ~200 MB | **<20 MB** |
| Idle memory | ~250 MB | **<30 MB** |
| Startup time | 3–8 s (JIT) | **<1 s** (AOT) |
| Database | MySQL/MSSQL (dual) | **PostgreSQL 16** |
| Storage | Azure Blob / Local | **Local / S3 (MinIO, RustFS)** |
| HTTPS | Manual PFX cert | **PEM cert, one env var** |

## Features

- Full Librum client API compatibility (auth, user, book sync, tags, folders, highlights, bookmarks)
- JWT authentication (2-month expiry, matches original)
- Streaming file upload/download (books up to 300 MB)
- Server-Sent Events for AI explanations (OpenAI)
- DeepL translation support
- Optional SMTP email (confirmation, password reset)
- Background cleanup jobs
- PostgreSQL 16 with automatic migrations
- Configurable storage: local filesystem or S3 (MinIO/RustFS compatible)
- Optional HTTPS via PEM certificate/key

## Quick Start

### Prerequisites

- Docker & Docker Compose
- Or: Rust 1.85+, PostgreSQL 16

### Docker Compose (recommended)

```bash
git clone https://github.com/YOUR_USER/librum-server-rust.git
cd librum-server-rust

# Start with HTTP only
docker compose up -d

# Or with HTTPS: generate cert and start
mkdir -p certs
openssl req -x509 -newkey rsa:4096 -sha256 -days 365 -nodes \
  -keyout certs/key.pem -out certs/cert.pem \
  -subj "/CN=librum-server"
docker compose up -d
```

The server will be available at:
- HTTP: `http://localhost:5000`
- HTTPS: `https://localhost:5001` (if cert configured)

### Manual (bare metal)

```bash
# Install PostgreSQL 16, then:
git clone https://github.com/YOUR_USER/librum-server-rust.git
cd librum-server-rust

# Configure
cp .env.example .env
# Edit .env with your database credentials

# Build & run
cargo build --release -p server
./target/release/server
```

### Client Configuration
Tell the client to use your self-hosted server by:

- (Linux) Editing ~/.config/Librum-Reader/Librum.conf and setting `selfHosted=true` and `serverHost` to your server's url (e.g. `serverHost=https://127.0.0.1:5001`)
- (Windows) Opening the registry editor (Press `Win + R` and search for `regedit`), navigating to `HKEY_CURRENT_USER\Software\Librum-Reader\Librum` and setting `selfHosted=true` and `serverHost` to your server's url


## Configuration

All settings via environment variables (prefix `LIBRUM__`, separator `__`):

| Variable | Default | Description |
|---|---|---|
| `DB_HOST` | `localhost` | PostgreSQL host |
| `DB_PORT` | `5432` | PostgreSQL port |
| `DB_NAME` | — | Database name |
| `DB_USER` | — | Database user |
| `DB_PASSWORD` | — | Database password |
| `JWT_KEY` | *(random)* | JWT signing secret |
| `JWT_ISSUER` | `librum-api` | JWT issuer |
| `STORAGE_BACKEND` | `local` | `local` or `s3` |
| `STORAGE_ROOT` | `./librum_storage` | Local storage path |
| `TLS_CERT_PATH` | — | PEM cert path (enables HTTPS) |
| `TLS_KEY_PATH` | — | PEM key path (enables HTTPS) |
| `ADMIN_EMAIL` | — | Admin user email (created on first run) |
| `ADMIN_PASSWORD` | — | Admin user password |
| `SMTP_ENDPOINT` | — | SMTP server (optional) |
| `OPENAI_TOKEN` | — | OpenAI API key (optional) |
| `DEEPL_TOKEN` | — | DeepL API key (optional) |

See `.env` for S3 (MinIO, RustFS, etc.) and other advanced options.

## Project Structure

```
crates/
├── common/    → domain models, DTOs, error types, config, repository traits
├── data/      → SeaORM entities, migrations, repository implementations
├── infra/     → JWT auth, middleware, storage (local/S3), email
├── services/  → business logic layer
├── server/    → HTTP routes, app builder, main binary
└── integration-tests/
```

## License

MIT
