# Rust dev image (D-007, D-013). Build: scripts/dev.sh builds it on demand.
FROM rust:1.100.0-trixie

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential cmake ninja-build clang libclang-dev pkg-config \
      libssl-dev libcurl4-openssl-dev python3 git ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add rustfmt clippy

WORKDIR /w
