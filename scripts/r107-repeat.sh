#!/usr/bin/env bash
# BUG-107 run plan: repeat all six bug107 tests (park, refused, stress) 20 times. Runs inside the container (scripts/dev.sh bash scripts/r107-repeat.sh); never on the host.
set -u
fail=0
for i in $(seq 1 20); do
  echo "=== run $i: $(date -u +%T) load: $(cut -d' ' -f1 /proc/loadavg)"
  if ! cargo test -q -p daemon --test bug107_session_thread 2>&1 | grep -E '^(test result|test .*FAILED|thread .* panicked)'; then
    fail=$((fail + 1))
  fi
done
echo "=== done; runs with no result line: $fail"
