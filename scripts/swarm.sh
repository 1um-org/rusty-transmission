#!/usr/bin/env bash
# Phase 4 U5: Docker Compose test swarm. For every named scenario: bring up a fresh stack (tracker, ref1, ref2, rs1, rs2;
# one network with internal: true), run the scenario in the driver container, write ci-logs/swarm-p4-<scenario>.log
# (driver output, tracker log, every daemon's log, result line), bring the stack down (always, also on failure).
#
# Usage: scripts/swarm.sh SCENARIO [SCENARIO ...]     (or `all` for the five U5 scenarios; `list` shows what exists)
# Env:   PROFILE=release|debug   Rust build mounted read-only into rs1/rs2 (default release; target/linux/<profile>)
#        SWARM_LOG_LEVEL=info    daemon log level (error|warn|info|debug|trace), e.g. debug for a diagnosis run
#        SWARM_TIMEOUT=540       seconds the driver may take per scenario
#        LOG_SUFFIX=             appended to the log name (swarm-p4-<scenario><suffix>.log)
#        KEEP=1                  leave the stack running after the last scenario (you must run scripts/swarm.sh down)
#        TRACKER_INTERVAL=20     tracker announce interval handed to clients, seconds
#        PROJ=swarmp4            compose project name (parallel runs need distinct names)
# Other:  scripts/swarm.sh down    remove the stack and its volumes
# Files:  docker/swarm/{compose.yml,settings.json,daemon-entry.sh}  tools/swarm/{swarm.py,scenarios.py,tracker.py}
#         target/swarm/out/<scenario>.json   machine readable result (per round: timings, per-peer evidence, checks)
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
PROFILE="${PROFILE:-release}"
export RS_BIN="$root/target/linux/$PROFILE"
export SWARM_OUT="$root/target/swarm/out"
export SWARM_LOG_LEVEL="${SWARM_LOG_LEVEL:-info}"
export TRACKER_INTERVAL="${TRACKER_INTERVAL:-20}"
# SWARM_ROUTE=1 gives the daemons a dead-end default route so that they send UDP (UDP trackers, uTP, DHT): without a
# route libtransmission has no source address and drops all UDP (tools/swarm/addroute.py). auto = on for the scenarios
# whose name starts with tracker-smoke, utp, udp, dht, lpd, u7- (set SWARM_ROUTE=0 or 1 to force).
route_mode="${SWARM_ROUTE:-auto}"
PROJ="${PROJ:-swarmp4}"      # compose project name (default swarmp4); a unit running in parallel sets its own, e.g. PROJ=u8
C=(docker compose -p "$PROJ" -f "$root/docker/swarm/compose.yml")
# Scenarios named u8-* (U8) also load docker/swarm/compose.u8.yml: the daemons' /cfg is mounted in the driver at /cfg/<daemon>,
# settings can be injected through /cfg/u8-overrides.json (docker/swarm/daemon-entry.u8.sh), and, for u8-watch*, the daemons run
# with restart: always so that the driver can restart one (RPC session_close, watch-dir is only read at daemon start).
set_compose() {
  C=(docker compose -p "$PROJ" -f "$root/docker/swarm/compose.yml")
  case "$1" in u8-*) C+=(-f "$root/docker/swarm/compose.u8.yml") ;; esac
  case "$1" in u8-watch*) export U8_RESTART=always ;; *) export U8_RESTART=no ;; esac
}
TIMEOUT="${SWARM_TIMEOUT:-540}"
SUF="${LOG_SUFFIX:-}"
mkdir -p "$SWARM_OUT" "$root/ci-logs"

down() { "${C[@]}" down -v --remove-orphans -t 20 >/dev/null 2>&1; }

case "${1:-}" in
"") echo "usage: $0 SCENARIO... | all | list | down"; exit 2 ;;
down) down; exit 0 ;;
list) "${C[@]}" run --rm -T driver list 2>/dev/null; down; exit 0 ;;
all) set -- rs-to-ref ref-to-rs ref-to-ref rs-to-rs mixed ;;
esac
[ -x "$RS_BIN/transmission-daemon" ] || { echo "FAIL: $RS_BIN/transmission-daemon missing (scripts/dev.sh cargo build --release -p daemon -p utils)"; exit 1; }

trap '[ "${KEEP:-}" = 1 ] || down' EXIT
fail=0
for s in "$@"; do
  log="$root/ci-logs/swarm-p4-$s$SUF.log"
  set_compose "$s"
  down
  rm -f "$SWARM_OUT/$s.json"
  case "$route_mode" in
    auto) case "$s" in tracker-smoke*|utp*|udp*|dht*|lpd*|u7-*) export SWARM_ROUTE=1 ;; *) export SWARM_ROUTE=0 ;; esac ;;
    *) export SWARM_ROUTE="$route_mode" ;;
  esac
  {
    echo "# swarm scenario $s  $(date -u +%FT%TZ)  profile=$PROFILE  log-level=$SWARM_LOG_LEVEL  udp-route=$SWARM_ROUTE"
    echo "# git $(git rev-parse --short HEAD)  rs binary: $(ls -l "$RS_BIN/transmission-daemon" | awk '{print $5, $6, $7, $8}')"
    echo "# reference image $(docker image inspect -f '{{.Id}}' rusty-transmission/reference:4.1.4 | cut -c1-19)  dev image $(docker image inspect -f '{{.Id}}' rusty-transmission/dev:latest | cut -c1-19)"
  } >"$log"
  if ! "${C[@]}" up -d tracker ref1 ref2 rs1 rs2 >>"$log" 2>&1; then
    echo "RESULT scenario=$s status=FAIL (stack did not start)" | tee -a "$log"; fail=1; continue
  fi
  internal=$(docker network inspect -f '{{.Internal}}' "${PROJ}_swarm" 2>/dev/null)
  echo "# network ${PROJ}_swarm internal=$internal" >>"$log"
  if [ "$internal" != true ]; then
    echo "RESULT scenario=$s status=FAIL (network is not internal)" | tee -a "$log"; fail=1; down; continue
  fi
  echo "# ---- driver" >>"$log"
  perl -e 'alarm shift; exec @ARGV' $((TIMEOUT + 30)) \
    "${C[@]}" run --rm -T --entrypoint timeout driver "$TIMEOUT" python3 /swarm/swarm.py run "$s" --out=/out >>"$log" 2>&1
  rc=$?
  echo "# ---- container states (service status exit-code oom-killed restart-count finished-at)" >>"$log"
  for svc in tracker ref1 ref2 rs1 rs2; do
    cid=$("${C[@]}" ps -a -q "$svc" 2>/dev/null | head -1)
    [ -n "$cid" ] && echo "$svc $(docker inspect -f '{{.State.Status}} exit={{.State.ExitCode}} oom={{.State.OOMKilled}} restarts={{.RestartCount}} {{.State.FinishedAt}}' "$cid")" >>"$log"
  done
  for svc in tracker ref1 ref2 rs1 rs2; do
    { echo "# ---- logs $svc"; "${C[@]}" logs --no-color --no-log-prefix "$svc" 2>&1; } >>"$log"
  done
  if [ "$rc" -ne 0 ] && ! grep -q "^[0-9:]* RESULT scenario=$s " "$log"; then
    echo "RESULT scenario=$s status=FAIL (driver exit $rc, no result line: timeout or crash)" >>"$log"
  fi
  [ "$rc" -eq 0 ] || fail=1
  # BUG-62: also print the failing rounds, so that a gate wrapper keeping only stdout still has the evidence of a failure
  grep -h "^[0-9:]* FAIL scenario=$s " "$log" | cut -c1-600
  grep -h "RESULT scenario=$s " "$log" | tail -1
  down
done
exit $fail
