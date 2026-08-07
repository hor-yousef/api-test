FROM rust:1.97
WORKDIR /app

COPY . .

RUN cargo build --release

CMD ["target/release/"]
