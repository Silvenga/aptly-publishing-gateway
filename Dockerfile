FROM rust:1-trixie AS chef
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release -p api

FROM debian:trixie-slim
COPY --from=builder /app/target/release/aptly-publish-api /usr/local/bin/aptly-publish-api

EXPOSE 8080
VOLUME ["/config"]
ENV APTLY_PUBLISH_BIND=0.0.0.0:8080
ENV APTLY_PUBLISH_CONFIG=/config/config.toml

ENTRYPOINT ["aptly-publish-api"]
