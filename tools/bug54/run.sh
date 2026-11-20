#!/bin/sh
# BUG-54 case (d) test: a seeding daemon whose tracker is paused (accepts, never answers) at shutdown must finish
# `session_close` at about the 10 s web deadline (session.601 fix), not at the 15 s tr_sessionClose deadline.
# Usage: tools/bug54/run.sh [rust|ref]   (default rust; "ref" = C++ 4.1.4, which has the original defect and is expected to FAIL)
# Needs Docker and the local images rusty-transmission/reference:4.1.4 and rusty-transmission/transmission:latest (read only use).
# Measures host-side from just before the close RPC to `docker wait` returning (about 0.3 s overhead included).
# Bound: PASS if exit time < ${BUG54_BOUND:-13} s. Fixed code: about 10 s deadline + 0.8 s RPC close + 1 s curl wait granularity;
# unfixed: about 16 s. Exit code 0 PASS, 1 FAIL. Everything created is removed at the end (project swa, volumes).
set -u
KIND=${1:-rust}
BOUND=${BUG54_BOUND:-13}
HERE=$(cd "$(dirname "$0")" && pwd)
case "$KIND" in
  rust) export DAEMON_IMAGE=rusty-transmission/transmission:latest ;;
  ref)  export DAEMON_IMAGE=rusty-transmission/reference:4.1.4 ;;
  *) echo "usage: $0 [rust|ref]"; exit 2 ;;
esac
C="docker compose -p swa -f $HERE/compose.yml"
now() { perl -MTime::HiRes=time -e 'printf "%.3f", time'; }
cleanup() { $C down -v --remove-orphans >/dev/null 2>&1; }
trap cleanup EXIT
cleanup
$C up -d tracker daemon driver >/dev/null || { echo "FAIL (setup): compose up"; exit 1; }
# dead-end default route in the daemon's netns, as in the swarm (so libtransmission has a source address)
docker run --rm --network container:A85-B54-daemon --cap-add NET_ADMIN -v "$HERE/../swarm:/swarm:ro" \
  --entrypoint python3 rusty-transmission/reference:4.1.4 /swarm/addroute.py tracker || echo "note: addroute failed"
docker exec A85-B54-driver python3 /bug54/driver.py prepare || { echo "FAIL (setup): prepare"; exit 1; }
docker pause A85-B54-tracker >/dev/null || { echo "FAIL (setup): pause"; exit 1; }
t0=$(now)
docker exec A85-B54-driver python3 /bug54/driver.py close || { echo "FAIL (setup): close"; exit 1; }
docker wait A85-B54-daemon >/dev/null
t1=$(now)
code=$(docker inspect -f '{{.State.ExitCode}}' A85-B54-daemon)
secs=$(perl -e "printf '%.2f', $t1 - $t0")
if perl -e "exit(($t1 - $t0) < $BOUND ? 0 : 1)"; then v=PASS; rc=0; else v=FAIL; rc=1; fi
echo "BUG-54 case (d) [$KIND]: daemon close took $secs s (exit code $code), bound < $BOUND s: $v"
exit $rc
