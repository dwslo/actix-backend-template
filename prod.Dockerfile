# ---- Build stage ----
FROM rust:latest as build
WORKDIR /app

# System deps for sqlx/postgres TLS if needed
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Cache deps
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() { println!("build placeholder"); }' > src/main.rs
RUN cargo build --release
# Real sources
COPY src ./src
COPY migrations ./migrations
# Enable offline SQLx compile (optional)
ENV SQLX_OFFLINE=true
RUN cargo build --release

# ---- Runtime stage ----
FROM debian:bookworm-slim
RUN useradd -m appuser
WORKDIR /home/appuser
COPY --from=build /app/target/release/actix-postgres-app /usr/local/bin/actix-postgres-app
ENV RUST_LOG=info
USER appuser
EXPOSE 8080
CMD ["/usr/local/bin/actix-postgres-app"]
