#!/usr/bin/env bash
# Run inside the dev container: scripts/dev.sh bash docs/audit/batches/A106/c100-repeat.sh [N]
# Repeats tests::bug100_regress (BUG-100: T0, T1, T2, T3) N times (default 20),
# each under timeout 120; prints rc, the result line and the wall time per run.
set -u
n="${1:-20}"; fail=0
cargo test -p libtransmission --lib --no-run >/dev/null 2>&1 || { echo "build failed"; exit 2; }
for i in $(seq 1 "$n"); do
  s=$SECONDS
  out=$(timeout 120 cargo test -p libtransmission --lib tests::bug100_regress 2>&1); rc=$?
  echo "run $i rc=$rc $(echo "$out" | grep 'test result') wall=$((SECONDS - s))s"
  [ "$rc" -eq 0 ] || { fail=$((fail+1)); echo "$out" | tail -20; }
done
echo "failures: $fail of $n"; [ "$fail" -eq 0 ]
