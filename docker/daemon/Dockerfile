# syntax=docker/dockerfile:1

FROM rust:1.100.0-trixie AS builder

ARG TARGETARCH

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY .cargo ./.cargo
COPY vendor ./vendor
COPY crates ./crates
COPY xtask ./xtask

ENV CARGO_TERM_COLOR=never
RUN --mount=type=cache,id=tr-daemon-${TARGETARCH}-target,target=/src/target,sharing=locked \
    cargo build --release --locked --offline -p transmission-daemon --bin transmission-daemon \
 && mkdir -p /out \
 && install -m 0755 -s target/release/transmission-daemon /out/transmission-daemon

FROM debian:trixie-slim AS runtime-base

ARG UID=1000
ARG GID=1000
ARG GIT_COMMIT=unknown
ARG GIT_DIRTY=unknown

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      ca-certificates tzdata \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --gid "$GID" transmission \
 && useradd --uid "$UID" --gid "$GID" --no-create-home --home-dir /config \
      --shell /usr/sbin/nologin transmission \
 && mkdir -p /config /downloads/complete /downloads/incomplete /watch /usr/share/doc/transmission \
 && chown -R "$UID:$GID" /config /downloads /watch

COPY --from=builder /out/transmission-daemon /usr/local/bin/transmission-daemon
# Embedded Public Suffix List (crates/tr-codec/data/psl.bin, from public_suffix_list.dat): Mozilla Public License 2.0.
# License: /usr/share/doc/transmission/PSL-LICENSE; source: https://publicsuffix.org/list/public_suffix_list.dat.
COPY COPYING /usr/share/doc/transmission/COPYING
COPY crates/tr-codec/data/PSL-LICENSE /usr/share/doc/transmission/PSL-LICENSE
RUN chmod 0644 /usr/share/doc/transmission/COPYING /usr/share/doc/transmission/PSL-LICENSE

LABEL org.rusty-transmission.git-commit="$GIT_COMMIT" \
      org.rusty-transmission.git-dirty="$GIT_DIRTY" \
      org.rusty-transmission.source-hash-file="/usr/share/doc/transmission/source-hash.txt" \
      org.rusty-transmission.sbom-file="/usr/share/doc/transmission/sbom.cdx.json" \
      org.opencontainers.image.title="Rusty Transmission daemon" \
      org.opencontainers.image.description="Transmission BitTorrent daemon, pure-Rust rewrite, non-root image" \
      org.opencontainers.image.licenses="GPL-2.0-only OR GPL-3.0-only" \
      org.opencontainers.image.revision="$GIT_COMMIT"

ENV HOME=/config
ENV MALLOC_ARENA_MAX=2
VOLUME ["/config", "/downloads", "/watch"]
EXPOSE 9091/tcp 51413/tcp 51413/udp

USER $UID:$GID

HEALTHCHECK --interval=30s --timeout=10s --start-period=20s --retries=3 \
  CMD ["/usr/local/bin/transmission-daemon", "--healthcheck"]

ENTRYPOINT ["/usr/local/bin/transmission-daemon", "entrypoint"]
CMD []
