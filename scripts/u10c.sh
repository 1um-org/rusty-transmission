#!/usr/bin/env bash
# U10c CPU investigation: own compose project (u10c) on the U5 swarm compose file, Rust binary from target/linux-u10c/release.
# Usage: scripts/u10c.sh up | down | drv <u10c.py args...> | perf-image
#   up    fresh stack (tracker ref1 ref2 rs1 rs2, dead-end route so uTP works), then baseline settings
#   drv   run tools/u10c/u10c.py inside a throw-away driver container (e.g. drv seed 20 ref1,rs1)
#   down  remove the stack and its volumes
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
export RS_BIN="$root/target/linux-u10c/release" SWARM_OUT="$root/target/u10c/out" SWARM_ROUTE=1 SWARM_LOG_LEVEL=info
export TRACKER_INTERVAL="${TRACKER_INTERVAL:-30}"
C=(docker compose -p u10c -f "$root/docker/swarm/compose.yml")
case "${1:-}" in
up) "${C[@]}" down -v --remove-orphans -t 10 >/dev/null 2>&1
    "${C[@]}" up -d --no-deps tracker ref1 ref2 rs1 rs2 2>&1 | tail -3
    [ "${PIPESTATUS[0]}" -eq 0 ] || { echo "u10c: compose up failed; no baseline run" >&2; exit 1; }
    "$0" drv baseline ;;
drv) shift; "${C[@]}" run --rm -T --no-deps -v "$root/tools/u10c:/u10c:ro" --entrypoint python3 driver /u10c/u10c.py "$@" ;;
down) "${C[@]}" down -v --remove-orphans -t 10 ;;
*) echo "usage: $0 up|down|drv ..."; exit 2 ;;
esac
