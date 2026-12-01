# syntax=docker/dockerfile:1

# ---------- Build stage ----------
FROM rust:1.97-slim-bookworm AS builder

# rust-s3 uses native-tls, which links against OpenSSL.
# (SQLite is bundled by sqlx, so it needs nothing extra.)
RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy only what the build needs (see .dockerignore).
COPY Cargo.toml Cargo.lock ./
COPY migration ./migration
COPY src ./src

# Cache the cargo registry and target dir between builds, so only changed
# crates are recompiled. The binary is copied out because cache mounts are
# not part of the image.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked --bin axum_project \
    && cp target/release/axum_project /usr/local/bin/axum_project

# ---------- Runtime stage ----------
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Run as an unprivileged user.
RUN useradd --system --create-home --uid 10001 app \
    && mkdir -p /app/data \
    && chown app:app /app/data

WORKDIR /app
COPY --from=builder /usr/local/bin/axum_project /usr/local/bin/axum_project

# Defaults suited to a container. Override any of them with `-e` / compose.
#  - HOST must be 0.0.0.0, or the server is unreachable from outside the container.
#  - The SQLite file lives in /app/data so it can be kept in a volume.
#  - S3_ENDPOINT / S3_ACCESS_KEY / S3_SECRET_KEY / S3_BUCKET should be set to
#    your RustFS server: 127.0.0.1 inside the container is the container itself.
ENV HOST=0.0.0.0 \
    PORT=3000 \
    DATABASE_URL="sqlite:///app/data/db.sqlite?mode=rwc" \
    RUST_LOG="axum_project=info,tower_http=info,sea_orm=warn"

VOLUME ["/app/data"]
EXPOSE 3000

USER app
CMD ["axum_project"]
