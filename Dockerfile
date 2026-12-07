# Multi-stage production Dockerfile for Rahmie Clinic (Laravel for Rust + Vite/React)
FROM node:24-slim AS frontend-builder
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY resources ./resources
COPY public ./public
COPY tsconfig.json vite.config.ts ./
RUN npm run build

FROM rust:1.100-slim-bookworm AS rust-builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY --from=frontend-builder /app/public/build ./public/build
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 curl && rm -rf /var/lib/apt/lists/* \
    && groupadd --system rahmie && useradd --system --gid rahmie --home /app rahmie
COPY --from=rust-builder /app/target/release/rahmie /usr/local/bin/rahmie
COPY --from=frontend-builder /app/public ./public
RUN mkdir -p /app/storage && chown -R rahmie:rahmie /app
USER rahmie
EXPOSE 8000
HEALTHCHECK --interval=15s --timeout=5s --start-period=10s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8000/up || exit 1
CMD ["rahmie", "serve"]
