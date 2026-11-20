#!/usr/bin/env bash
# P6 unit UT: run tools/swarm/ut_udp.py against the C++ reference daemon and the Rust daemon, each in its own container with
# NO network (--network none: only loopback, nothing can reach a public host). Output: ci-logs/ut-udp-<mode>-<kind>.log.
# Usage: tools/swarm/ut_udp.sh MODE [ut_udp.py options...]      e.g.  tools/swarm/ut_udp.sh normal --seconds 50 --hosts dual,dead
# Env:   RS_BIN=<dir with transmission-daemon built for linux> (default target/linux/debug), KINDS="ref rs"
#        UT_PREFIX=p6-ut  container name prefix (cname = <prefix>-<kind>-<mode>; set a private one, the script does `docker rm -f` on it)
#        The daemon is launched aligned to phase 5.0 s of the 10 s wall-clock cycle (HK-27; ut_udp.py --phase, passed options win).
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mode="${1:?usage: $0 MODE [options]}"; shift
RS_BIN="${RS_BIN:-$root/target/linux/debug}"
mkdir -p "$root/ci-logs"
for kind in ${KINDS:-ref rs}; do
  out="$root/ci-logs/ut-udp-${mode//[:\/]/_}-$kind.log"
  if [ "$kind" = ref ]; then img=rusty-transmission/reference:4.1.4; bin=/usr/local/bin/transmission-daemon; else img=rusty-transmission/dev:latest; bin=/rt/transmission-daemon; fi
  cname="${UT_PREFIX:-p6-ut}-$kind-${mode//[^a-zA-Z0-9]/-}"; docker rm -f "$cname" >/dev/null 2>&1
  docker run --rm --name "$cname" --network none --entrypoint python3 \
    -v "$root/tools/swarm:/ut:ro" -v "$root/docker/swarm:/swarm:ro" \
    -v "$RS_BIN:/rt:ro" "$img" /ut/ut_udp.py --daemon "$bin" --mode "$mode" "$@" > "$out" 2>&1
  echo "$kind rc=$? -> $out"
done
