# syntax=docker/dockerfile:1

# ---- 1. Front-end assets (Tailwind CSS, xterm.js bundle, fonts). Node never reaches the runtime image.
FROM node:22-bookworm-slim AS assets
WORKDIR /build
COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY scripts ./scripts
COPY js ./js
COPY style ./style
COPY src ./src
COPY public ./public
RUN npm run build:assets

# ---- 2. Rust: native server (ssr) and WebAssembly (hydrate) through cargo-leptos.
FROM rust:1-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config ca-certificates curl && rm -rf /var/lib/apt/lists/*
RUN rustup target add wasm32-unknown-unknown
RUN cargo install cargo-leptos --locked
RUN cargo install wasm-bindgen-cli --version 0.2.130 --locked
WORKDIR /app
ARG FLAREARC_VERSION=dev
ENV FLAREARC_VERSION=${FLAREARC_VERSION}
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY src ./src
COPY --from=assets /build/public ./public
RUN printf '%s\n' "$FLAREARC_VERSION" > /app/VERSION && cargo leptos build --release

# ---- 3. Runtime: the binary and the site folder only. No toolchain, no Node, no secrets.
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /nonexistent --shell /usr/sbin/nologin flarearc
WORKDIR /app
COPY --from=build /app/target/release/flarearc /app/flarearc
COPY --from=build /app/target/site /app/site
COPY --from=build /app/target/release/hash.txt /app/hash.txt
COPY --from=build /app/VERSION /app/VERSION
ENV LEPTOS_OUTPUT_NAME=flarearc \
    LEPTOS_SITE_ROOT=/app/site \
    LEPTOS_SITE_PKG_DIR=pkg \
    LEPTOS_SITE_ADDR=0.0.0.0:8080 \
    LEPTOS_HASH_FILES=true \
    LEPTOS_HASH_FILE_NAME=hash.txt \
    LEPTOS_ENV=PROD \
    RUST_LOG=info
USER 10001
EXPOSE 8080
ENTRYPOINT ["/app/flarearc"]
