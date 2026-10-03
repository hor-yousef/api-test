# ---------- Build ----------
FROM rust:1.97.1-slim-trixie AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY .sqlx ./.sqlx
COPY migrations ./migrations

RUN mkdir -p src/bin/server src/lib \
    && echo 'pub fn dummy() {}' > src/lib/lib.rs \
    && echo 'fn main() {}' > src/bin/server/main.rs \
    && SQLX_OFFLINE=true cargo build --release --bin api_server \
    && rm -rf src

COPY src ./src
COPY templates ./templates

RUN touch src/lib/lib.rs src/bin/server/main.rs \
    && SQLX_OFFLINE=true cargo build --release --bin api_server \
    && strip target/release/api_server
RUN mkdir -p /app/db && chown -R 65532:65532 /app/db

# ---------- Runtime ----------
FROM gcr.io/distroless/cc-debian13:nonroot

WORKDIR /app

COPY --chown=nonroot:nonroot --from=builder /app/target/release/api_server ./api_server
COPY --chown=nonroot:nonroot --from=builder /app/templates ./templates
COPY --chown=nonroot:nonroot --from=builder /app/db ./db

VOLUME ["/app/db"]

EXPOSE 8080

ENTRYPOINT ["/app/api_server"]
