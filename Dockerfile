# Rust API + worker image (used by docker-compose for both the `api` and
# `worker` services — they share one binary set, different commands).

# ---- build stage ----
FROM rust:1-bookworm AS builder
WORKDIR /app

# Copy the workspace (web app is excluded via .dockerignore).
COPY Cargo.toml Cargo.lock* ./
COPY crates ./crates
COPY apps/api ./apps/api
COPY apps/worker ./apps/worker
COPY migrations ./migrations

RUN cargo build --release --bin rustpulse-api --bin rustpulse-worker

# ---- runtime stage ----
FROM debian:bookworm-slim AS runtime
WORKDIR /app

# ca-certificates for future outbound HTTPS (live providers).
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/rustpulse-api /usr/local/bin/rustpulse-api
COPY --from=builder /app/target/release/rustpulse-worker /usr/local/bin/rustpulse-worker

EXPOSE 8080
CMD ["rustpulse-api"]
