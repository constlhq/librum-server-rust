[English Doc](README.md) | 中文文档

# Librum Server — Rust 实现

[Librum Reader](https://github.com/Librum-Reader/Librum) 的**自托管后端服务**，使用 Rust 重写。与原版 Librum 桌面端/移动端客户端完全 API 兼容。

## 为什么要重写？

[官方 Librum-Server](https://github.com/Librum-Reader/Librum-Server)（C# / ASP.NET Core 8.0）的自托管版本已经很久没有更新，目前已无法正常使用：

- Pomelo MySQL EF Core 驱动兼容性问题
- Docker 镜像过大（~200 MB），内存占用高（空闲 ~250 MB）
- 双模式架构（Azure 云 + 自托管）增加了大量未充分测试的代码路径

Rust 重写解决了这些问题：

| | 原版 C# | Rust 版 |
|---|---|---|
| Docker 镜像 | ~200 MB | **<20 MB** |
| 空闲内存 | ~250 MB | **<30 MB** |
| 启动时间 | 3–8 秒（JIT 编译） | **<1 秒**（AOT 编译） |
| 数据库 | MySQL/MSSQL（双模式） | **PostgreSQL 16** |
| 存储 | Azure Blob / 本地 | **本地 / S3（MinIO、RustFS）** |
| HTTPS | 手动配置 PFX 证书 | **PEM 证书，一个环境变量** |

## 功能

- 完整 Librum 客户端 API 兼容（认证、用户、书籍同步、标签、文件夹、高亮、书签）
- JWT 认证（2 个月有效期，与原版一致）
- 文件流式上传/下载（最大 300 MB）
- AI 解释（OpenAI Server-Sent Events）
- DeepL 翻译
- SMTP 邮件（邮箱验证、密码重置）
- 后台定时清理任务
- PostgreSQL 16 自动建表迁移
- 存储自由切换：本地文件系统或 S3（MinIO/RustFS 兼容）
- 可选 HTTPS（PEM 证书/私钥）

## 快速开始

### 前置条件

- Docker & Docker Compose
- 或者：Rust 1.85+, PostgreSQL 16

### Docker Compose（推荐）

```bash
git clone https://github.com/YOUR_USER/librum-server-rust.git
cd librum-server-rust

# HTTP 启动
docker compose up -d

# 或启用 HTTPS：先生成证书
mkdir -p certs
openssl req -x509 -newkey rsa:4096 -sha256 -days 365 -nodes \
  -keyout certs/key.pem -out certs/cert.pem \
  -subj "/CN=librum-server"
docker compose up -d
```

服务端口：
- HTTP: `http://localhost:5000`
- HTTPS: `https://localhost:5001`（配置证书后）

### 手动部署（裸机）

```bash
git clone https://github.com/YOUR_USER/librum-server-rust.git
cd librum-server-rust

# 配置
cp .env.example .env
# 编辑 .env 填写数据库连接信息

# 编译并启动
cargo build --release -p server
./target/release/server
```

### 客户端设置

让客户端使用你的自托管服务器，方法如下：

- (Linux)：编辑 ~/.config/Librum-Reader/Librum.conf，将 selfHosted 设置为 true，并将 serverHost 设置为你的服务器 URL，例如：serverHost=https://127.0.0.1:5001
- (Windows)：打开注册表编辑器（按 Win + R，输入并搜索 regedit），导航到 HKEY_CURRENT_USER\Software\Librum-Reader\Librum，然后将 selfHosted 设置为 true，并将 serverHost 设置为你的服务器 URL。


## 配置说明

所有配置通过环境变量设置（前缀 `LIBRUM__`，分隔符 `__`）：

| 变量 | 默认值 | 说明 |
|---|---|---|
| `DB_HOST` | `localhost` | PostgreSQL 地址 |
| `DB_PORT` | `5432` | PostgreSQL 端口 |
| `DB_NAME` | — | 数据库名 |
| `DB_USER` | — | 数据库用户 |
| `DB_PASSWORD` | — | 数据库密码 |
| `JWT_KEY` | *(随机)* | JWT 签名密钥 |
| `JWT_ISSUER` | `librum-api` | JWT 签发者 |
| `STORAGE_BACKEND` | `local` | `local` 或 `s3` |
| `STORAGE_ROOT` | `./librum_storage` | 本地存储路径 |
| `TLS_CERT_PATH` | — | PEM 证书路径（开启 HTTPS） |
| `TLS_KEY_PATH` | — | PEM 私钥路径（开启 HTTPS） |
| `ADMIN_EMAIL` | — | 管理员邮箱（首次启动自动创建） |
| `ADMIN_PASSWORD` | — | 管理员密码 |
| `SMTP_ENDPOINT` | — | SMTP 服务器（可选） |
| `OPENAI_TOKEN` | — | OpenAI API Key（可选） |
| `DEEPL_TOKEN` | — | DeepL API Key（可选） |

S3 (MinIO, RustFS, etc.) 等高级配置见 `.env` 文件注释。

## 项目结构

```
crates/
├── common/    → 领域模型、DTO、错误类型、配置、仓储 trait
├── data/      → SeaORM 实体、数据库迁移、仓储实现
├── infra/     → JWT 认证、中间件、存储（本地/S3）、邮件
├── services/  → 业务逻辑层
├── server/    → HTTP 路由、应用组装、主入口
└── integration-tests/
```

## License

MIT
