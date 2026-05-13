FROM rust:1.93-alpine AS builder
RUN apk add --no-cache musl-dev pkgconfig openssl-dev
WORKDIR /app

# Copy workspace Cargo.toml and lock
COPY Cargo.toml Cargo.lock ./

# Copy individual crate Cargo.toml files
COPY crates/common/Cargo.toml crates/common/
COPY crates/data/Cargo.toml crates/data/
COPY crates/infra/Cargo.toml crates/infra/
COPY crates/services/Cargo.toml crates/services/
COPY crates/server/Cargo.toml crates/server/
COPY crates/integration-tests/Cargo.toml crates/integration-tests/

# Stub source files to cache deps
RUN mkdir -p crates/common/src crates/data/src crates/infra/src \
    crates/services/src crates/server/src crates/integration-tests/src && \
    for d in common data infra services server integration-tests; do \
        echo 'fn main() {}' > crates/$d/src/main.rs 2>/dev/null || true; \
        echo '' > crates/$d/src/lib.rs 2>/dev/null || true; \
    done
RUN cargo build --release 2>/dev/null || true

# Copy actual source and build
COPY crates/ crates/
RUN cargo build --release -p server

# Runtime
FROM alpine:3.22
RUN addgroup -S librum && adduser -S librum -G librum
RUN apk add --no-cache ca-certificates
COPY --from=builder /app/target/release/server /usr/local/bin/librum-server
USER librum
EXPOSE 5000
VOLUME /var/lib/librum-server/storage
ENV LIBRUM__STORAGE_ROOT=/var/lib/librum-server/storage
ENV LIBRUM__DB_HOST=postgres
ENV LIBRUM__DB_PORT=5432
ENV LIBRUM__DB_NAME=librum
ENV LIBRUM__DB_USER=librum
ENV LIBRUM__DB_PASSWORD=postgres
CMD ["librum-server"]
