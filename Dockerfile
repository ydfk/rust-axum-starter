FROM rust:1.100.1-alpine AS builder

RUN apk add --no-cache musl-dev
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY migrations ./migrations
COPY .sqlx ./.sqlx
ENV SQLX_OFFLINE=true
COPY src ./src
RUN cargo build --release --locked

FROM alpine:3.25.1

RUN apk add --no-cache ca-certificates tzdata \
    && addgroup -S appgroup \
    && adduser -S appuser -G appgroup

WORKDIR /app
COPY --from=builder /app/target/release/rust-axum-starter ./rust-axum-starter
COPY config ./config

RUN mkdir -p /app/data \
    && chown -R appuser:appgroup /app

USER appuser
EXPOSE 31000

CMD ["./rust-axum-starter"]

