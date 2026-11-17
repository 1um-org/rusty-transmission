#!/usr/bin/env bash
# Phase 4 U11a: soak-stall reproducer (docker/u11/compose.yml, tools/u11/stall.py, docs/phase4/U11-stall.md).
#   scripts/u11.sh up    PROJ BIN_DIR   start a detached project (PROJ: u11 + [a-z0-9_-]*); BIN_DIR holds transmission-daemon
#   scripts/u11.sh status PROJ          counters, stall files, container states
#   scripts/u11.sh down  PROJ           collect logs to ci-logs/u11-p4-<PROJ>*.log, remove containers and volumes
# Env (up): U11_SECONDS=3600 U11_LEECHERS=4 U11_MIB=96 U11_PIECE_KIB=2048 U11_CHAOS=alt,seedlim,flap,noise U11_STALL_S=25 LEECH_LOG_LEVEL=debug U11_MAX_RUNS
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
cmd="${1:-}"; PROJ="${2:-}"
# PROJ feeds rm -rf below: only the compose project-name charset (no slash, no dots), so no path can escape target/u11.
[[ "$PROJ" =~ ^u11[a-z0-9_-]*$ ]] || { echo "PROJ must match ^u11[a-z0-9_-]*\$ (got '$PROJ')"; exit 2; }
export RS_BIN="${RS_BIN:-/tmp}"   # compose needs a value for every subcommand (down, ps)
export LOGS="$root/target/u11/$PROJ/logs" OUT="$root/target/u11/$PROJ/out" U11_TAG="$PROJ"
C=(docker compose -p "$PROJ" -f "$root/docker/u11/compose.yml")
case "$cmd" in
up)
  export RS_BIN="$(cd "$3" && pwd)"
  [ -x "$RS_BIN/transmission-daemon" ] || { echo "no daemon in $RS_BIN"; exit 1; }
  "${C[@]}" down -v --remove-orphans -t 5 >/dev/null 2>&1
  rm -rf "$root/target/u11/$PROJ"; mkdir -p "$LOGS" "$OUT"
  { echo "git $(git rev-parse --short HEAD) bin=$RS_BIN sha=$(shasum -a 256 "$RS_BIN/transmission-daemon" | cut -c1-16)"; env | grep -E '^U11_|^LEECH_' ; } >"$OUT/info.txt"
  "${C[@]}" up -d >"$OUT/compose-up.log" 2>&1 || { cat "$OUT/compose-up.log"; exit 1; }
  [ "$(docker network inspect -f '{{.Internal}}' "${PROJ}_net")" = true ] || { echo "network not internal"; "${C[@]}" down -v -t 5; exit 1; }
  echo "up: $PROJ"
  ;;
status)
  cat "$OUT/info.txt" | head -3
  cat "$OUT/${PROJ}-counters.json" 2>/dev/null; echo
  tail -n 4 "$OUT/${PROJ}-driver.log" 2>/dev/null
  ls "$OUT" | grep -c 'stall-.*json$' | sed 's/^/stall json files: /'
  docker ps -a --filter "label=com.docker.compose.project=$PROJ" --format '{{.Names}} {{.Status}}'
  ;;
down)
  d="$root/ci-logs"
  cp "$OUT/${PROJ}-driver.log" "$d/u11-p4-$PROJ-driver.log" 2>/dev/null
  cp "$OUT/${PROJ}-counters.json" "$d/u11-p4-$PROJ-counters.json" 2>/dev/null
  cp "$OUT/info.txt" "$d/u11-p4-$PROJ-info.txt" 2>/dev/null
  for n in tracker ref1 rs1 rsl1 rsl2 rsl3 rsl4 driver; do "${C[@]}" ps -a --format '{{.Name}} {{.Status}}' 2>/dev/null | grep -- "-$n-" ; done >"$d/u11-p4-$PROJ-containers.log"
  "${C[@]}" down -v --remove-orphans -t 10 >/dev/null 2>&1
  echo "down: $PROJ"
  ;;
*) echo "usage: $0 up|status|down PROJ [BIN_DIR]"; exit 2 ;;
esac
