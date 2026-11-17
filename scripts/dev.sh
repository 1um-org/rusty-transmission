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

exec docker run --rm "${tty[@]}" \
  -v "$root":/w \
  -v rusty-transmission-cargo-registry:/usr/local/cargo/registry \
  -w /w \
  -e CARGO_TARGET_DIR=/w/target/linux \
  -e CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" \
  -e TMPDIR=/tmp \
  "$image" "$@"
