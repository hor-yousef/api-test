# ---------- Build ----------
FROM rust:1.97.1-bookworm AS builder

WORKDIR /app

COPY . .

RUN cargo build --release --bin api_server


# ---------- Runtime ----------
FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/api_server /app/api_server

EXPOSE 8080

CMD ["./api_server"]
