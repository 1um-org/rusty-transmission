# Rust dev image (D-007, D-013). Build: scripts/dev.sh builds it on demand.
FROM rust:1.100.0-trixie

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential cmake ninja-build clang libclang-dev pkg-config \
      libssl-dev libcurl4-openssl-dev python3 git ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && rustup component add rustfmt clippy

# Locales that upstream's JSONTest uses (otherwise those cases are skipped). Env fix only; no test changes.
RUN apt-get update && apt-get install -y --no-install-recommends locales \
 && for l in da_DK fr_FR ru_RU; do echo "$l.UTF-8 UTF-8" >> /etc/locale.gen; done \
 && locale-gen && rm -rf /var/lib/apt/lists/*

# Phase 4 U2 (D-162 b): pinned nightly for Miri and AddressSanitizer. Stable 1.100.0 stays the
# default toolchain (build, CI); use `cargo +nightly-2026-11-10 ...`. Nothing here changes the stable build.
ARG NIGHTLY=nightly-2026-11-10
ENV NIGHTLY=$NIGHTLY
RUN rustup toolchain install $NIGHTLY --profile minimal -c miri -c rust-src -c rustfmt \
 && rustup default 1.100.0 \
 && cargo +$NIGHTLY miri setup

# llvm-symbolizer for AddressSanitizer / LeakSanitizer stack traces (scripts/asan.sh).
RUN apt-get update && apt-get install -y --no-install-recommends llvm-19 \
 && ln -sf /usr/lib/llvm-19/bin/llvm-symbolizer /usr/local/bin/llvm-symbolizer \
 && rm -rf /var/lib/apt/lists/*

# cargo-deny for the supply-chain gate (UNS-00, PD-2; ci-inner.sh step [h]). Pinned; --locked.
RUN cargo install --locked cargo-deny --version 0.21.0

WORKDIR /w
