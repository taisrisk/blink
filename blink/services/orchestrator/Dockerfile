FROM rust:1.80 as builder
WORKDIR /app
COPY . .
RUN cargo build --release --bin blink-orchestrator

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/blink-orchestrator /usr/local/bin/
CMD ["blink-orchestrator"]
