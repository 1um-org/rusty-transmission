# Rusty Transmission daemon image (Phase 5, D-201). Build context = repository root:
#   docker build -f docker/daemon/Dockerfile -t rusty-transmission/transmission:latest .
# Local only; never pushed.

# ---------------------------------------------------------------- builder
FROM rust:1.100.0-trixie AS builder

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential cmake ninja-build clang libclang-dev pkg-config \
      libssl-dev libcurl4-openssl-dev python3 ca-certificates jq \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /src
# Context is filtered by docker/daemon/Dockerfile.dockerignore (Cargo files, crates/, tools/*/ manifests
# and sources for the workspace members, upstream/third-party and upstream/web/public_html, COPYING;
# the paths are listed in docker/daemon/copy-sources.txt).
COPY Cargo.toml Cargo.lock COPYING ./
# Vendored crates.io sources (UNS-00, PD-2): the build is offline (--offline) from vendor/.
COPY .cargo ./.cargo
COPY vendor ./vendor
COPY crates ./crates
COPY tools ./tools
COPY upstream/third-party ./upstream/third-party
COPY upstream/web/public_html ./upstream/web/public_html

# Source hash over every path in docker/daemon/copy-sources.txt (the shared list minus tools and upstream/third-party, which the dockerignore trims; same command as scripts/docker-ci.sh):
# recorded in the image, asserted by docker-ci. Files the builder does not COPY above (the shipped scripts) are copied here for the hash.
COPY docker/daemon/copy-sources.txt docker/daemon/entrypoint.sh docker/daemon/healthcheck.sh docker/daemon/sbom.jq ./docker/daemon/
RUN { find $(grep -v -e '^#' -e '^tools$' -e '^upstream/third-party$' docker/daemon/copy-sources.txt) -type f -not -path '*/transmission-test-*' -not -path '*/target/*' -not -path '*/__pycache__/*' \
      | LC_ALL=C sort | xargs sha256sum | sha256sum | cut -d' ' -f1; } > /src-hash.txt \
 && echo "source-hash $(cat /src-hash.txt)"

ENV CARGO_TERM_COLOR=never
# The cached target dir decides staleness by mtime; touch every workspace file so cargo always recompiles from these sources.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    find crates tools -type f -exec touch {} + \
 && cargo build --release --locked --offline -p daemon -p utils \
 && mkdir -p /out \
 && for b in transmission-daemon transmission-remote transmission-create transmission-edit transmission-show; do \
      install -m 0755 -s "target/release/$b" "/out/$b"; \
    done

# CycloneDX 1.5 SBOM (HK-16), offline: normal dependencies of daemon and utils for the build platform, with the Cargo.lock checksums.
# Only files already in the source hash (Cargo.lock, vendor/, crates/, docker/daemon/sbom.jq) feed it; no timestamp, no random id.
# The runtime stage appends the Debian package list.
RUN cargo metadata --offline --locked --format-version 1 --filter-platform "$(rustc -vV | sed -n 's/^host: //p')" > /tmp/metadata.json \
 && awk '/^\[\[package\]\]/{n="";v="";s=""} /^name = /{gsub(/"/,"",$3);n=$3} /^version = /{gsub(/"/,"",$3);v=$3} /^source = /{gsub(/"/,"",$3);s=$3} /^checksum = /{gsub(/"/,"",$3);print n,v,s,$3}' Cargo.lock > /tmp/locks.txt \
 && jq -f docker/daemon/sbom.jq --rawfile locks /tmp/locks.txt /tmp/metadata.json > /sbom.cdx.json \
 && echo "sbom components: $(jq '.components | length' /sbom.cdx.json)"

# ---------------------------------------------------------------- runtime
FROM debian:trixie-slim

ARG UID=1000
ARG GID=1000
ARG GIT_COMMIT=unknown
ARG GIT_DIRTY=unknown

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      libcurl4t64 libssl3t64 ca-certificates jq tzdata \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --gid "$GID" transmission \
 && useradd --uid "$UID" --gid "$GID" --no-create-home --home-dir /config \
      --shell /usr/sbin/nologin transmission \
 && mkdir -p /config /downloads/complete /downloads/incomplete /watch \
 && chown -R "$UID:$GID" /config /downloads /watch

LABEL org.rusty-transmission.git-commit="$GIT_COMMIT" org.rusty-transmission.git-dirty="$GIT_DIRTY"
# OCI image annotations. Labels never enter the source hash (it is computed in the builder stage from files only).
# No source URL (this repo records none; .gitmodules names only the upstream) and no created date (it would make rebuilds differ).
LABEL org.opencontainers.image.title="Rusty Transmission daemon" \
      org.opencontainers.image.description="Transmission BitTorrent daemon, Rust port, non-root image" \
      org.opencontainers.image.licenses="GPL-2.0-only OR GPL-3.0-only" \
      org.opencontainers.image.revision="$GIT_COMMIT"
COPY --from=builder /src-hash.txt /usr/share/doc/transmission/source-hash.txt
COPY --from=builder /sbom.cdx.json /usr/share/doc/transmission/sbom.cdx.json
COPY --from=builder /src/docker/daemon/sbom.jq /tmp/sbom.jq
# Append the installed Debian packages (dpkg-query order is by name; no dates), then drop the filter.
RUN dpkg-query -W -f='${binary:Package}\t${Version}\t${Architecture}\n' | LC_ALL=C sort > /tmp/debs.txt \
 && jq -f /tmp/sbom.jq --rawfile debs /tmp/debs.txt /usr/share/doc/transmission/sbom.cdx.json > /tmp/sbom.out \
 && mv /tmp/sbom.out /usr/share/doc/transmission/sbom.cdx.json \
 && chmod 0644 /usr/share/doc/transmission/sbom.cdx.json \
 && rm -f /tmp/sbom.jq /tmp/debs.txt
COPY --from=builder /out/ /usr/local/bin/
COPY --from=builder /src/upstream/web/public_html /usr/share/transmission/public_html
COPY --from=builder /src/COPYING /usr/share/doc/transmission/COPYING
COPY docker/daemon/entrypoint.sh docker/daemon/healthcheck.sh /usr/local/bin/
RUN chmod 0755 /usr/local/bin/entrypoint.sh /usr/local/bin/healthcheck.sh

LABEL org.rusty-transmission.source-hash-file=/usr/share/doc/transmission/source-hash.txt \
      org.rusty-transmission.sbom-file=/usr/share/doc/transmission/sbom.cdx.json
ENV TRANSMISSION_WEB_HOME=/usr/share/transmission/public_html \
    HOME=/config

VOLUME ["/config", "/downloads", "/watch"]
EXPOSE 9091/tcp 51413/tcp 51413/udp

USER $UID:$GID

HEALTHCHECK --interval=30s --timeout=10s --start-period=20s --retries=3 \
  CMD ["/usr/local/bin/healthcheck.sh"]

ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]
CMD []
