# syntax=docker/dockerfile:1

ARG TARGETARCH
FROM rust:1.100.0-trixie AS builder

ARG TARGETARCH

WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY .cargo ./.cargo
COPY vendor ./vendor
COPY crates ./crates
COPY xtask ./xtask

ENV CARGO_TERM_COLOR=never
# Builder-only release overrides (DECISIONS.md DD-1): line tables + build ID, split into a .debug file below.
ENV CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
    CARGO_PROFILE_RELEASE_STRIP=none \
    CARGO_PROFILE_RELEASE_SPLIT_DEBUGINFO=off \
    RUSTFLAGS="-C link-arg=-Wl,--build-id=sha1"
ARG GIT_COMMIT=unknown
ENV TR_GIT_COMMIT=$GIT_COMMIT
# Copy out of the cache mount first, then split: the cached target/ binary is never modified.
RUN --mount=type=cache,id=tr-daemon-${TARGETARCH}-target,target=/src/target,sharing=locked \
    if [ "$TARGETARCH" = arm64 ]; then export CARGO_PROFILE_RELEASE_OPT_LEVEL=s; fi \
 && cargo build --release --locked --offline -p transmission-daemon --bin transmission-daemon \
 && mkdir -p /out \
 && install -m 0755 target/release/transmission-daemon /out/transmission-daemon \
 && objcopy --only-keep-debug /out/transmission-daemon /out/transmission-daemon.debug \
 && strip --strip-all /out/transmission-daemon

# Debug symbols for the shipped binary; exported by `cargo xtask image`, never in the runtime image.
FROM scratch AS debuginfo
COPY --from=builder /out/transmission-daemon.debug /transmission-daemon.debug

FROM debian:trixie-slim AS runtime-files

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

# The arm64 Debian base alone fills the runtime budget. Omit optional
# legacy iconv modules in a fresh layer. glibc provides UTF-8 internally.
FROM runtime-files AS runtime-utf8
RUN find /usr/lib/aarch64-linux-gnu/gconv -depth -delete
FROM scratch AS runtime-arm64
COPY --from=runtime-utf8 / /

FROM runtime-files AS runtime-amd64
FROM runtime-${TARGETARCH} AS runtime-base
ARG UID=1000
ARG GID=1000
ARG GIT_COMMIT=unknown
ARG GIT_DIRTY=unknown
COPY --from=builder /out/transmission-daemon /usr/local/bin/transmission-daemon
# Embedded Public Suffix List (crates/tr-codec/data/psl.bin, from public_suffix_list.dat): Mozilla Public License 2.0.
# License: /usr/share/doc/transmission/PSL-LICENSE; source: https://publicsuffix.org/list/public_suffix_list.dat.
COPY --chmod=0644 COPYING /usr/share/doc/transmission/COPYING
COPY --chmod=0644 crates/tr-codec/data/PSL-LICENSE /usr/share/doc/transmission/PSL-LICENSE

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
