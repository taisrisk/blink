FROM rust:1.80 as builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin blink-marketplace-manager

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/blink-marketplace-manager /usr/local/bin/
CMD ["blink-marketplace-manager"]
