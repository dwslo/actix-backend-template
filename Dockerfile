# ---- Build stage ----
FROM rust:latest AS build
WORKDIR /app

# System deps for build (OpenSSL headers etc.)
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Cache deps
COPY Cargo.toml Cargo.lock ./
COPY .sqlx ./.sqlx
COPY src ./src
COPY migrations ./migrations
# If you use SQLX offline, copy the data file
# COPY sqlx-data.json ./sqlx-data.json
# Only set this if you actually have sqlx-data.json
ENV DATABASE_URL=postgres://postgres:postgres@localhost:5432/aihub
ENV SQLX_OFFLINE=true

# Produce smaller binary
ENV RUSTFLAGS="-C target-cpu=native -C strip=symbols"
RUN cargo build --release

# ---- Runtime stage ----
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates tzdata \
    # If using native-tls/openssl at runtime, keep libssl:
    libssl3 \
  && rm -rf /var/lib/apt/lists/*

# Non-root user
RUN useradd -m -U -s /usr/sbin/nologin appuser
WORKDIR /home/appuser

COPY --from=build /app/target/release/aihub /usr/local/bin/aihub

ENV RUST_LOG=info
USER appuser

# Make sure this matches what your server actually binds to
EXPOSE 8111

# Optional: healthcheck (tweak path/port)
# HEALTHCHECK --interval=30s --timeout=3s --retries=3 \
#   CMD wget -qO- http://127.0.0.1:8111/health || exit 1

CMD ["/usr/local/bin/aihub"]
