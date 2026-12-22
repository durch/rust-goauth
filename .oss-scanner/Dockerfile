# Build environment for Anthropic's OSS Scanner.
# https://github.com/anthropics/oss-scanner
# Network access is available while this image builds and removed afterwards, so
# every dependency has to be fetched here.
FROM rust:1-bookworm

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates clang cmake git libssl-dev make pkg-config python3 \
    && rm -rf /var/lib/apt/lists/*

COPY . /src
WORKDIR /src

ENV RUSTFLAGS="-C force-frame-pointers=yes"

# Cargo.lock is not committed, so resolve the versions a new consumer would get.
# `cargo fetch` also downloads the dependencies of optional features.
RUN cargo generate-lockfile && cargo fetch --locked
ENV CARGO_NET_OFFLINE=true

RUN cargo build --locked --all-targets

RUN cargo test --locked || echo "WARNING: cargo test reported failures"
