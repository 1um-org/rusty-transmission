#!/usr/bin/env bash
# Phase 5 (P5-U6): build the daemon image for each platform and smoke-test it. Local only: never pushes.
# Last line `DOCKER-CI PASS` or `DOCKER-CI FAIL: <which>`; exit 0 / 1. Log: ci-logs/docker-ci-p5.log.
#
#   scripts/docker-ci.sh
#   PLATFORMS="linux/arm64" scripts/docker-ci.sh        default "linux/arm64 linux/amd64" (amd64 is emulated on an arm64 host)
#
# Per platform: scripts/docker-build.sh <arch> (-> rusty-transmission/transmission:<arch>), then
# IMAGE=rusty-transmission/transmission:<arch> PLATFORM=<platform> scripts/docker-smoke.sh.
# A failed build skips that platform's smoke test (reported as "build"). The platforms run one after the other, all of
# them even after a failure. Per-step logs: ci-logs/docker-build-p5-<arch>.log, ci-logs/docker-smoke-p5-<arch>.log.
# Env: IMAGE_REPO (default rusty-transmission/transmission), BUILD_TIMEOUT (secs, default 3000), SMOKE_TIMEOUT (default 2400).
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

PLATFORMS="${PLATFORMS:-linux/arm64 linux/amd64}"
REPO="${IMAGE_REPO:-rusty-transmission/transmission}"
BUILD_TIMEOUT="${BUILD_TIMEOUT:-3000}"
SMOKE_TIMEOUT="${SMOKE_TIMEOUT:-2400}"
LOG="$root/ci-logs/docker-ci-p5.log"
mkdir -p "$root/ci-logs"; : >"$LOG"
exec > >(tee -a "$LOG") 2>&1

say() { echo "$(date -u +%H:%M:%S) $*"; }
bounded() { perl -e 'alarm shift; exec @ARGV' "$@"; }

verdict() {   # verdict <failed-list...>: print the final line once the tee has drained, then exit
  sleep 1
  if [ "$#" -eq 0 ]; then echo "DOCKER-CI PASS"; sleep 1; exit 0; fi
  local IFS=';'; echo "DOCKER-CI FAIL: $*"; sleep 1; exit 1
}

PLATS=()
for p in ${PLATFORMS//,/ }; do
  case "${p#linux/}" in
    amd64|arm64) PLATS+=("linux/${p#linux/}") ;;
    *) echo "docker-ci: unsupported platform '$p' (linux/amd64 or linux/arm64)"; verdict "bad PLATFORMS=$PLATFORMS" ;;
  esac
done
[ ${#PLATS[@]} -gt 0 ] || verdict "no platform given"
command -v docker >/dev/null || verdict "docker not found"

say "# docker-ci platforms=${PLATS[*]} repo=$REPO git=$(git rev-parse --short HEAD 2>/dev/null) host=$(uname -m)"
FAILED=(); ROWS=()
for plat in "${PLATS[@]}"; do
  arch="${plat#linux/}"; image="$REPO:$arch"
  say "== $plat: build"
  t0=$(date +%s)
  bounded "$BUILD_TIMEOUT" "$root/scripts/docker-build.sh" "$arch"; brc=$?
  bsecs=$(( $(date +%s) - t0 ))
  if [ $brc != 0 ]; then
    say "FAIL: build of $plat (exit $brc, see ci-logs/docker-build-p5-$arch.log)"
    FAILED+=("$plat build"); ROWS+=("$plat|FAIL (${bsecs}s)|skipped"); continue
  fi
  say "== $plat: smoke"
  t1=$(date +%s)
  IMAGE="$image" PLATFORM="$plat" bounded "$SMOKE_TIMEOUT" "$root/scripts/docker-smoke.sh"; src=$?
  ssecs=$(( $(date +%s) - t1 ))
  last=$(tail -1 "$root/ci-logs/docker-smoke-p5-$arch.log" 2>/dev/null)
  if [ $src = 0 ] && [ "$last" = "DOCKER-SMOKE PASS" ]; then
    ROWS+=("$plat|ok (${bsecs}s)|PASS (${ssecs}s)")
  else
    say "FAIL: smoke test of $plat (exit $src): $last"
    FAILED+=("$plat smoke"); ROWS+=("$plat|ok (${bsecs}s)|FAIL (${ssecs}s)")
  fi
done

say "== summary"
{ printf '%-14s %-14s %s\n' PLATFORM BUILD SMOKE
  for r in "${ROWS[@]}"; do IFS='|' read -r a b c <<<"$r"; printf '%-14s %-14s %s\n' "$a" "$b" "$c"; done; } | while IFS= read -r l; do say "$l"; done
verdict ${FAILED[@]+"${FAILED[@]}"}
