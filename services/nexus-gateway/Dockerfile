# Stage 1: Build and test the Rust WebSocket gateway
FROM rust:alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /app

COPY Cargo.toml ./
COPY src ./src

RUN cargo test --release
RUN cargo build --release

# Stage 2: Minimal runtime image
FROM alpine:3.20

RUN apk add --no-cache ca-certificates

WORKDIR /app

COPY --from=builder /app/target/release/nexus-gateway /usr/local/bin/nexus-gateway

EXPOSE 8080

CMD ["nexus-gateway"]
