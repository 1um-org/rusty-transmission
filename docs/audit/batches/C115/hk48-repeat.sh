#!/usr/bin/env bash
# HK-48: repeat the rw31e_daemon test binary. Runs inside the container (scripts/dev.sh bash docs/audit/batches/C115/hk48-repeat.sh <serial|parallel> <runs>); never on the host.
# serial: --test-threads=1; parallel: default threads. Prints each failing run and a summary; exits non-zero on any failure.
set -u
mode=${1:?serial|parallel}
runs=${2:?runs}
built=$(cargo test -p daemon --test rw31e_daemon --no-run 2>&1)
echo "$built" | tail -3
# "  Executable tests/rw31e_daemon.rs (<path relative to the workspace root>)"
bin=$(echo "$built" | sed -n 's/^ *Executable tests\/rw31e_daemon\.rs (\(.*\))$/\1/p' | head -1)
[ -x "$bin" ] || { echo "no test binary"; exit 2; }
args=()
[ "$mode" = serial ] && args=(--test-threads=1)
fail=0
for i in $(seq 1 "$runs"); do
  out=$("$bin" -q "${args[@]}" 2>&1)
  rc=$?
  if [ $rc -ne 0 ]; then
    fail=$((fail + 1))
    echo "=== run $i FAILED rc=$rc"
    echo "$out" | grep -E 'FAILED|panicked|test result' | head -10
  fi
done
echo "=== $mode: $runs runs, $fail failed, $((runs - fail)) passed"
[ "$fail" -eq 0 ]
