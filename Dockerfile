# ---------- Build ----------
FROM rust:1.97.1-slim-trixie AS builder

WORKDIR /app

# Dependency files
COPY Cargo.toml Cargo.lock ./
COPY .sqlx ./.sqlx

# Create dummy source files for dependency caching
RUN mkdir -p src/bin/server src/lib \
    && echo 'pub fn dummy() {}' > src/lib/lib.rs \
    && echo 'fn main() {}' > src/bin/server/main.rs \
    && SQLX_OFFLINE=true cargo build --release --bin api_server \
    && rm -rf src

# Actual source
COPY src ./src

# Build application
RUN SQLX_OFFLINE=true cargo build --release --bin api_server \
    && strip target/release/api_server


# ---------- Runtime ----------
FROM gcr.io/distroless/cc-debian13:nonroot

WORKDIR /app

COPY --from=builder /app/target/release/api_server ./api_server

EXPOSE 8080

ENTRYPOINT ["/app/api_server"]
