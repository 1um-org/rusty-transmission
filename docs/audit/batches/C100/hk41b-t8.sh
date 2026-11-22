#!/bin/bash
# HK-41 part b (C108-H41b): T8's median of 19 intervals, measured N times unmutated and under mutation N-T8 (drift:
# `next = now + every` instead of `deadline + every`, diff from ci-logs/C100-S2m-mut-N-T8.log), at forced k = 1, 2, 4 and with
# the calibration (env unset). Runs INSIDE the Linux dev container (see hk41b-mutations.sh for the docker line; same
# environment). Prints every "T8:" line. Environment: HT_OUT (default /w/ci-logs/hk41b-t8), HT_RUNS (default 10).
set -u
OUT=${HT_OUT:-/w/ci-logs/hk41b-t8}
RUNS=${HT_RUNS:-10}
mkdir -p "$OUT/orig"
F=/w/crates/libtransmission/src/ev_loop.rs
cp "$F" "$OUT/orig/ev_loop.rs"
awk 'f && !/^(diff |index |--- |\+\+\+ |@@ |[ +\\-])/ {exit} /^diff --git/ {f=1} f {print}' /w/ci-logs/C100-S2m-mut-N-T8.log > "$OUT/N-T8.diff"
T=tests::rw31f_golden::thread_cases::t8_repeating_timer_does_not_drift
SUM=$OUT/summary.txt
echo "hk41b-t8 start $(date -u +%FT%TZ) runs=$RUNS uptime: $(uptime)" > "$SUM"
for variant in unmutated mutated; do
  cp "$OUT/orig/ev_loop.rs" "$F"
  if [ "$variant" = mutated ]; then patch -p1 --fuzz=3 --no-backup-if-mismatch -d /w < "$OUT/N-T8.diff" > "$OUT/apply.log" 2>&1 || { echo "APPLY-FAILED" >> "$SUM"; cp "$OUT/orig/ev_loop.rs" "$F"; exit 1; }; fi
  cargo test -p libtransmission --lib --no-run > "$OUT/build-$variant.log" 2>&1
  for k in 1 2 4 calib; do
    pass=0; fail=0
    for n in $(seq 1 "$RUNS"); do
      if [ "$k" = calib ]; then unset TR_TEST_DEADLINE_SCALE; else export TR_TEST_DEADLINE_SCALE=$k; fi
      cargo test -p libtransmission --lib "$T" -- --exact --nocapture > "$OUT/run.log" 2>&1 && pass=$((pass + 1)) || fail=$((fail + 1))
      echo "$variant k=$k run $n: $(grep -o 'T8: .*' "$OUT/run.log" | head -1)" >> "$SUM"
    done
    echo "$variant k=$k: $RUNS runs, $pass pass, $fail fail" >> "$SUM"
  done
done
cp "$OUT/orig/ev_loop.rs" "$F"
cmp -s "$OUT/orig/ev_loop.rs" "$F" && echo "ev_loop.rs restored identical: yes" >> "$SUM"
echo "hk41b-t8 end $(date -u +%FT%TZ) uptime: $(uptime)" >> "$SUM"
cat "$SUM"
