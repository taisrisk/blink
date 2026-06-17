FROM rust:1.80 as builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin blink-relay

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/blink-relay /usr/local/bin/
CMD ["blink-relay"]
