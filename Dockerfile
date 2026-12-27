FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock LICENSE ./
COPY src ./src
RUN cargo build --locked --release

FROM debian:bookworm-slim
LABEL org.opencontainers.image.licenses="LicenseRef-Fcheck-1.0"
COPY LICENSE /usr/share/doc/fcheck/copyright
COPY --from=build /app/target/release/fcheck /usr/local/bin/fcheck
WORKDIR /data
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/fcheck"]
