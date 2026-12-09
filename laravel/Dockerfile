# syntax=docker/dockerfile:1

# Stage 1: Build frontend assets (Inertia + React + Tailwind via Vite Plus)
FROM node:26-slim AS frontend-builder
WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund

COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

# Stage 2: Build Laravel Rust release binary
FROM rust:1.100-slim-trixie AS rust-builder
WORKDIR /app

ENV CARGO_BUILD_BUILD_DIR="{workspace-root}/target"

COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY database ./database
COPY src ./src

RUN cargo build --release --locked

# Stage 3: Minimal non-root runtime image
FROM debian:trixie-slim AS runtime
WORKDIR /app

# Daily cache-bust epoch (passed by CI) ensures OS security upgrades (e.g. glibc)
# are refreshed without invalidating the frontend-builder or rust-builder stages.
ARG RUNTIME_APT_EPOCH=0

RUN apt-get update \
    && apt-get upgrade -y --no-install-recommends \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 laravel \
    && useradd --system --uid 10001 --gid laravel --home-dir /app --shell /usr/sbin/nologin laravel

COPY --from=rust-builder /app/target/release/laravel /app/laravel
COPY --from=frontend-builder /app/public /app/public
COPY resources/views /app/resources/views

RUN mkdir -p /app/storage/app /app/storage/logs \
    && chown -R laravel:laravel /app

USER 10001

ENV APP_ENV=local \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    LOG_LEVEL=info \
    SESSION_DRIVER=memory \
    CACHE_STORE=memory \
    QUEUE_CONNECTION=sync \
    BROADCAST_CONNECTION=log \
    MAIL_MAILER=log \
    INERTIA_SSR=false

EXPOSE 8000

HEALTHCHECK --interval=15s --timeout=3s --start-period=5s --retries=3 \
    CMD ["curl", "-fsS", "http://127.0.0.1:8000/up"]

CMD ["/app/laravel", "serve", "--host", "0.0.0.0", "--port", "8000"]
