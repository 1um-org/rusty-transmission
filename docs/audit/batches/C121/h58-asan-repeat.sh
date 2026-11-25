#!/usr/bin/env bash
# HK-58: run the bug86_regress ASan group N times. Runs INSIDE the container with the asan env:
#   scripts/dev.sh env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-asan ASAN_JOBS=1 bash /w/docs/audit/batches/C121/h58-asan-repeat.sh <N>
set -u
N=${1:?N}
pass=0; fail=0
for i in $(seq 1 "$N"); do
  echo "--- asan run $i $(date -u +%FT%TZ)"
  if bash /w/scripts/asan.sh test tests::bug86_regress; then pass=$((pass+1)); echo "run=$i PASS"; else fail=$((fail+1)); echo "run=$i FAIL"; fi
done
echo "=== $N asan runs, $pass passed, $fail failed"
[ "$fail" -eq 0 ]
