# Rusty Transmission daemon image (Phase 5, D-201). Build context = repository root:
#   docker build -f docker/daemon/Dockerfile -t rusty-transmission/transmission:latest .
# Local only; never pushed.

# ---------------------------------------------------------------- builder
FROM rust:1.100.0-trixie AS builder

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential cmake ninja-build clang libclang-dev pkg-config \
      libssl-dev libcurl4-openssl-dev python3 ca-certificates \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /src
# Context is filtered by docker/daemon/Dockerfile.dockerignore (Cargo files, crates/, tools/*/ manifests
# and sources for the workspace members, upstream/third-party and upstream/web/public_html, COPYING).
COPY Cargo.toml Cargo.lock COPYING ./
COPY crates ./crates
COPY tools ./tools
COPY upstream/third-party ./upstream/third-party
COPY upstream/web/public_html ./upstream/web/public_html

ENV CARGO_TERM_COLOR=never
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p daemon -p utils \
 && mkdir -p /out \
 && for b in transmission-daemon transmission-remote transmission-create transmission-edit transmission-show; do \
      install -m 0755 -s "target/release/$b" "/out/$b"; \
    done

# ---------------------------------------------------------------- runtime
FROM debian:trixie-slim

ARG UID=1000
ARG GID=1000

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      libcurl4t64 libssl3t64 ca-certificates jq tzdata \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --gid "$GID" transmission \
 && useradd --uid "$UID" --gid "$GID" --no-create-home --home-dir /config \
      --shell /usr/sbin/nologin transmission \
 && mkdir -p /config /downloads/complete /downloads/incomplete /watch \
 && chown -R "$UID:$GID" /config /downloads /watch

COPY --from=builder /out/ /usr/local/bin/
COPY --from=builder /src/upstream/web/public_html /usr/share/transmission/public_html
COPY --from=builder /src/COPYING /usr/share/doc/transmission/COPYING
COPY docker/daemon/entrypoint.sh docker/daemon/healthcheck.sh /usr/local/bin/
RUN chmod 0755 /usr/local/bin/entrypoint.sh /usr/local/bin/healthcheck.sh

ENV TRANSMISSION_WEB_HOME=/usr/share/transmission/public_html \
    HOME=/config

VOLUME ["/config", "/downloads", "/watch"]
EXPOSE 9091/tcp 51413/tcp 51413/udp

USER $UID:$GID

HEALTHCHECK --interval=30s --timeout=10s --start-period=20s --retries=3 \
  CMD ["/usr/local/bin/healthcheck.sh"]

ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]
CMD []
