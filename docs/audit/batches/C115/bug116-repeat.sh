#!/usr/bin/env bash
# BUG-116 forcing: run the single bug110 curl-thread test N times (default 20) inside the dev container.
set -u
n=${1:-20}
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
cd "$root"
fails=0
for i in $(seq 1 "$n"); do
  echo "=== run $i"
  if ! scripts/dev.sh cargo test -p libtransmission --lib tests::bug110_regress::bug110_curl_thread_panic_aborts -- --exact; then
    fails=$((fails + 1))
  fi
done
echo "RESULT runs=$n failures=$fails"
[ "$fails" -eq 0 ]
