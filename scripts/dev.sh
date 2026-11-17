#!/usr/bin/env bash
# Run a command inside the Rust dev image with the repo mounted at /w.
# Usage: scripts/dev.sh cargo test -p tr-libb64-sys
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
image="rusty-transmission/dev:latest"

if ! docker image inspect "$image" >/dev/null 2>&1; then
  docker build -t "$image" -f "$root/docker/dev/Dockerfile" "$root/docker/dev" >&2
fi

tty=(-i)
[ -t 0 ] && [ -t 1 ] && tty=(-i -t)

uid=$(id -u); gid=$(id -g)
cargo_vol=rusty-transmission-cargo-registry
# The named cargo volume starts root-owned: give it to this uid (the top directory decides; a recursive chown runs once).
docker run --rm -u 0 --entrypoint sh -v "$cargo_vol":/cargo "$image" \
  -c '[ "$(stat -c %u /cargo)" = "$1" ] || chown -R "$1:$2" /cargo' _ "$uid" "$gid" >/dev/null

# Runs as the host uid/gid so files in the bind mount are not root-owned (A15-B17). HOME and CARGO_HOME are writable.
exec docker run --rm "${tty[@]}" --user "$uid:$gid" \
  -v "$root":/w \
  -v "$cargo_vol":/cargo \
  -w /w \
  -e HOME=/tmp \
  -e CARGO_HOME=/cargo \
  -e RUSTUP_HOME=/usr/local/rustup \
  -e CARGO_TARGET_DIR=/w/target/linux \
  -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" \
  -e TMPDIR=/tmp \
  "$image" "$@"
