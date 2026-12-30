FROM rust:1.99.1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock build.rs ./
COPY src/ ./src/
COPY migrations/ ./migrations/
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/mafia-engine /usr/local/bin/mafia-engine
USER 65532:65532
EXPOSE 3000
ENTRYPOINT ["/usr/local/bin/mafia-engine"]
