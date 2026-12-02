FROM node:24-trixie-slim AS assets

WORKDIR /app

COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci

COPY vite.config.ts tsconfig.json ./
COPY public public
COPY resources resources

# Vite bakes these into the bundle: they tell browsers where to reach Reverb.
ARG VITE_REVERB_APP_KEY
ARG VITE_REVERB_HOST=localhost
ARG VITE_REVERB_PORT=8080
ARG VITE_REVERB_SCHEME=http
RUN npm run build


FROM rust:1.100-slim-trixie AS build

WORKDIR /app

# .cargo/ stays out: its shared build-dir would put intermediate artifacts outside the target cache mount.
COPY Cargo.toml Cargo.lock build.rs ./
COPY database database
COPY src src

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/laravel-rust-uptime /usr/local/bin/


FROM debian:trixie-slim

RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home app

WORKDIR /app

COPY --from=assets /app/public public
COPY resources/views resources/views
COPY --chown=app:app storage storage
COPY --from=build /usr/local/bin/laravel-rust-uptime /usr/local/bin/

USER app

ENV SERVER_HOST=0.0.0.0
EXPOSE 8000 8080

ENTRYPOINT ["laravel-rust-uptime"]
