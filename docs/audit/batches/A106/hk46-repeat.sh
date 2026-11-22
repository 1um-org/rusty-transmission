#!/usr/bin/env bash
# Run inside the dev container: scripts/dev.sh bash docs/audit/batches/A106/hk46-repeat.sh [N] [TIMEOUT_S]
# Repeats the HK-46 test N times (default 20), each under timeout TIMEOUT_S (default 150); prints rc, result line, wall time.
# rc 124 = killed by the timeout (hang). Exit 0 only when every run passed.
set -u
n="${1:-20}"; t="${2:-150}"; fail=0
cargo test -p libtransmission --lib --no-run >/dev/null 2>&1 || { echo "build failed"; exit 2; }
for i in $(seq 1 "$n"); do
  s=$SECONDS
  out=$(timeout "$t" cargo test -p libtransmission --lib hk46_verify_done_queued_between_two_adds -- --test-threads=1 2>&1); rc=$?
  echo "run $i rc=$rc $(echo "$out" | grep 'test result') wall=$((SECONDS - s))s"
  [ "$rc" -eq 0 ] || fail=$((fail+1))
done
echo "failures: $fail of $n"; [ "$fail" -eq 0 ]
