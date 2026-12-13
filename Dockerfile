FROM rust:1.99.0-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p unless-mcp && \
    cp target/release/unless-mcp /unless-mcp

FROM debian:bookworm-slim
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=build /unless-mcp /usr/local/bin/unless-mcp
RUN mkdir /data && chown 10001:10001 /data
USER 10001:10001
ENV UNLESS_DB=/data/unless.sqlite3
CMD ["/usr/local/bin/unless-mcp"]
