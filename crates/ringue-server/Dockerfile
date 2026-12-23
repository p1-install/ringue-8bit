FROM rust:1.85-slim AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY crates/ringue-core ./crates/ringue-core
COPY crates/ringue-server ./crates/ringue-server
RUN cargo build --release -p ringue-server

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/ringue-server /usr/local/bin/ringue-server
ENV PORT=8080
EXPOSE 8080
CMD ["ringue-server"]
