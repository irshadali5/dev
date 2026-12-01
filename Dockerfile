# Multi-stage production container for dev-site
# Compatible with Kiri (Rust-based lightweight container runtime: https://runkiri.com)
#
# Build with Kiri:
#   kiri build -t dev-site .
#   (or with Docker CLI context: docker --context kiri build -t dev-site .)
#
# Run with Kiri:
#   kiri run -p 3000:3000 dev-site

FROM rust:1.85-slim-bookworm AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev curl ca-certificates && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown
RUN cargo install cargo-leptos --locked

COPY . .

RUN cargo leptos build --release

FROM debian:bookworm-slim AS runner

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 curl && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --shell /usr/sbin/nologin appuser \
    && mkdir -p /app/data /app/content /app/site

COPY --from=builder /app/target/release/app /app/server
COPY --from=builder /app/target/site /app/site
COPY --from=builder /app/content /app/content

RUN chown -R appuser:appuser /app

USER appuser

ENV LEPTOS_SITE_ROOT=/app/site
ENV LEPTOS_SITE_ADDR=0.0.0.0:3000
ENV LEPTOS_ENV=PROD
ENV STOOLAP_DB_PATH=/app/data/dev_site.stoolap

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:3000/healthz || exit 1

CMD ["/app/server"]
