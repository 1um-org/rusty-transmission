#!/usr/bin/env bash
# C108-M3: start scripts/miri.sh in a NAMED detached container (swc-c108m3-miri) so the caller can wait with `docker wait swc-c108m3-miri`.
# Usage: MIRI_ONLY=regex [MIRI_TIMEOUT=s] [MIRI_JOBS=n] [MIRI_TREE=1] scripts/c108-m2-miri.sh [module ...]
# Same mounts, user and environment as scripts/dev.sh + scripts/miri.sh (which it executes inside the container).
# After `docker wait`: `docker logs swc-c108m3-miri` is the console log; `docker rm swc-c108m3-miri` removes the container.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
image="rusty-transmission/dev:latest"
cargo_vol=rusty-transmission-cargo-registry
uid=$(id -u); gid=$(id -g)
docker run --rm -u 0 --entrypoint sh -v "$cargo_vol":/cargo "$image" \
  -c '[ "$(stat -c %u /cargo)" = "$1" ] || chown -R "$1:$2" /cargo' _ "$uid" "$gid" >/dev/null
exec docker run -d --name swc-c108m3-miri --user "$uid:$gid" \
  -v "$root":/w -v "$cargo_vol":/cargo -w /w \
  -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup \
  -e CARGO_TARGET_DIR=/w/target/linux-nightly -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" -e TMPDIR=/tmp \
  -e IN_CONTAINER=1 \
  -e MIRI_TIMEOUT="${MIRI_TIMEOUT:-300}" -e MIRI_TREE="${MIRI_TREE:-}" -e MIRI_ONLY="${MIRI_ONLY:-.}" \
  -e MIRI_SKIP="${MIRI_SKIP:-}" -e MIRI_JOBS="${MIRI_JOBS:-6}" \
  "$image" bash "${C108_M3_SCRIPT:-/w/scripts/miri.sh}" "$@"
