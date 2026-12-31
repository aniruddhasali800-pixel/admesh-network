FROM rust:1.88-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin ad-network-api
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/ad-network-api /usr/local/bin/ad-network-api
COPY config /app/config
WORKDIR /app
EXPOSE 8080
CMD ["ad-network-api"]

