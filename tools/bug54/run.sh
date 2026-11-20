#!/bin/sh
# BUG-54 case (d) test: a seeding daemon whose tracker is paused (accepts, never answers) at shutdown must finish
# `session_close` at about the 10 s web deadline (session.601 fix), not at the 15 s tr_sessionClose deadline.
# Usage: tools/bug54/run.sh [rust|ref]   (default rust; "ref" = C++ 4.1.4, which has the original defect and is expected to FAIL)
# Needs Docker and the local images rusty-transmission/reference:4.1.4 and rusty-transmission/transmission:latest (read only use).
# Measures host-side from just before the close RPC to `docker wait` returning (about 0.3 s overhead included).
# PASS only if the daemon exit code is 0 and 9 <= t < ${BUG54_BOUND:-13} s (below 9 s: case (d) not reproduced, FAIL). Fixed code: about 10 s deadline + 0.8 s RPC close + 1 s curl wait granularity;
# unfixed: about 16 s. Exit code 0 PASS, 1 FAIL, 2 usage. Everything created is removed at the end (project swa, volumes).
set -u
KIND=${1:-rust}
BOUND=${BUG54_BOUND:-13}
HERE=$(cd "$(dirname "$0")" && pwd)
case "$KIND" in
  rust) export DAEMON_IMAGE="${DAEMON_IMAGE:-rusty-transmission/transmission:latest}" ;;
  ref)  export DAEMON_IMAGE=rusty-transmission/reference:4.1.4 ;;
  *) echo "usage: $0 [rust|ref]"; exit 2 ;;
esac
C="docker compose -p swa -f $HERE/compose.yml"
MINT=9
WAIT_MAX=60
now() { perl -MTime::HiRes=time -e 'printf "%.3f", time'; }
cleanup() {
  docker unpause A85-B54-tracker >/dev/null 2>&1
  $C down -v --remove-orphans >/dev/null 2>&1
  left=$(docker ps -a --filter name=A85-B54- --format '{{.Names}}')
  [ -z "$left" ] || echo "warning: containers left behind: $left"
}
trap cleanup EXIT
trap 'exit 130' INT TERM
cleanup
$C up -d tracker daemon driver >/dev/null || { echo "FAIL (setup): compose up"; exit 1; }
# dead-end default route in the daemon's netns, as in the swarm (so libtransmission has a source address)
docker run --rm --name A85-B54-addroute --network container:A85-B54-daemon --cap-add NET_ADMIN -v "$HERE/../swarm:/swarm:ro" \
  --entrypoint python3 rusty-transmission/reference:4.1.4 /swarm/addroute.py tracker || { echo "FAIL (setup): addroute"; exit 1; }
docker exec A85-B54-driver python3 /bug54/driver.py prepare || { echo "FAIL (setup): prepare"; exit 1; }
docker pause A85-B54-tracker >/dev/null || { echo "FAIL (setup): pause"; exit 1; }
t0=$(now)
docker exec A85-B54-driver python3 /bug54/driver.py close || { echo "FAIL (setup): close"; exit 1; }
# wait for the daemon to stop, polling, with a deadline (macOS has no timeout)
while :; do
  st=$(docker inspect -f '{{.State.Status}}' A85-B54-daemon 2>/dev/null) || { echo "FAIL: docker inspect (status) failed"; exit 1; }
  [ "$st" = running ] || break
  t1=$(now)
  if perl -e "exit(($t1 - $t0) >= $WAIT_MAX ? 0 : 1)"; then echo "FAIL: daemon still running after $WAIT_MAX s (hung)"; exit 1; fi
  sleep 0.2
done
t1=$(now)
code=$(docker inspect -f '{{.State.ExitCode}}' A85-B54-daemon) || { echo "FAIL: docker inspect (exit code) failed"; exit 1; }
case "$code" in ''|*[!0-9]*) echo "FAIL: non-numeric exit code '$code'"; exit 1 ;; esac
secs=$(perl -e "printf '%.2f', $t1 - $t0")
if [ "$code" -ne 0 ]; then v="FAIL (exit code $code)"; rc=1
elif perl -e "exit(($t1 - $t0) < $MINT ? 0 : 1)"; then v="FAIL (case (d) not reproduced)"; rc=1
elif perl -e "exit(($t1 - $t0) < $BOUND ? 0 : 1)"; then v=PASS; rc=0
else v=FAIL; rc=1; fi
echo "BUG-54 case (d) [$KIND]: daemon close took $secs s (exit code $code), window $MINT <= t < $BOUND s: $v"
exit $rc
