FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --locked --release

FROM debian:bookworm-slim
COPY --from=build /app/target/release/fcheck /usr/local/bin/fcheck
WORKDIR /data
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/fcheck"]
