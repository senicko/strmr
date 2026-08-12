FROM rust:1-bookworm AS builder

RUN cargo install sqlx-cli \
    --version 0.9.0 \
    --no-default-features \
    --features postgres,native-tls

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/local/cargo/bin/sqlx /usr/local/bin/sqlx

WORKDIR /app

ENTRYPOINT ["sqlx"]
CMD ["migrate", "run"]
