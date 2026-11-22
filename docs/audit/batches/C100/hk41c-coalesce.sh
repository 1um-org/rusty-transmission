#!/bin/bash
# HK-41 part c (C108-H41c): the coalesce mutants against the tests that must kill them, N runs each, INSIDE the Linux dev
# container (docker line as in hk41b-mutations.sh, HC_OUT in place of HM_OUT). Mutants on ev_loop.rs (restored from a copy
# at the end; the same edits as hk41b-coalesce.sh):
#   M1 (ruled): activate / push_activation wake whenever `polling` is set, ignoring wake_pending
#       (`st.sched.wake_needed(true, None)` -> `st.sched.wake_needed(true, None) || st.sched.polling`, both places)
#   M2: both producers wake on every activation (`{ let _ = st.sched.wake_needed(true, None); true }`)
# Tests: P = ev_loop_wakes_at_most_one_per_poll_return (new, part c), C = ev_loop_waker_coalesces_cross_thread_activations.
# Cells: M0 (control) x P, C; M1 x P (must be killed in every run); M2 x C (must be killed in every run); M2 x P (shown).
# Environment: HC_OUT (default /w/ci-logs/hk41c-coalesce), HC_RUNS (default 20). TR_TEST_DEADLINE_SCALE is left as given.
set -u
OUT=${HC_OUT:-/w/ci-logs/hk41c-coalesce}
RUNS=${HC_RUNS:-20}
mkdir -p "$OUT/orig"
F=/w/crates/libtransmission/src/ev_loop.rs
cp "$F" "$OUT/orig/ev_loop.rs"
SUM=$OUT/summary.txt
echo "hk41c-coalesce start $(date -u +%FT%TZ) runs=$RUNS env TR_TEST_DEADLINE_SCALE=${TR_TEST_DEADLINE_SCALE:-unset} uptime: $(uptime)" > "$SUM"
P=tests::rw31f_golden::ev_loop_unit::ev_loop_wakes_at_most_one_per_poll_return
C=tests::rw31f_golden::ev_loop_unit::ev_loop_waker_coalesces_cross_thread_activations
for cell in M0:P M0:C M1:P M2:C M2:P; do
  variant=${cell%%:*}
  tn=${cell##*:}
  cp "$OUT/orig/ev_loop.rs" "$F"
  python3 - "$variant" "$F" <<'PY'
import sys
v, f = sys.argv[1], sys.argv[2]
s = open(f).read()
old = "st.sched.wake_needed(true, None)\n"
assert s.count(old) == 2, s.count(old)
if v == "M1":
    s = s.replace(old, "st.sched.wake_needed(true, None) || st.sched.polling\n")
elif v == "M2":
    s = s.replace(old, "{ let _ = st.sched.wake_needed(true, None); true }\n")
open(f, "w").write(s)
PY
  cargo test -p libtransmission --lib --no-run > "$OUT/build-$cell.log" 2>&1 || { echo "$cell BUILD-FAILED" >> "$SUM"; continue; }
  echo "$cell: ev_loop.rs lines changed vs original: $(diff "$OUT/orig/ev_loop.rs" "$F" | grep -c '^>')" >> "$SUM"
  eval "T=\$$tn"
  pass=0; fail=0
  for n in $(seq 1 "$RUNS"); do
    log="$OUT/$variant-$tn-$n.log"
    if cargo test -p libtransmission --lib "$T" -- --exact --nocapture > "$log" 2>&1; then pass=$((pass + 1)); r=pass; else fail=$((fail + 1)); r=FAIL; fi
    echo "  $cell run $n: $r | $(grep -oE 'wakes-per-poll: .*|wakes [0-9]+ > blocking-poll .*|HK-41: wakes never .*|wakes: [0-9]+ for 100 .*' "$log" | head -1 | cut -c1-200)" >> "$SUM"
  done
  echo "$cell: $RUNS runs, $pass pass (mutant survives / control ok), $fail fail (mutant killed)" >> "$SUM"
done
cp "$OUT/orig/ev_loop.rs" "$F"
cmp -s "$OUT/orig/ev_loop.rs" "$F" && echo "ev_loop.rs restored identical: yes" >> "$SUM"
echo "hk41c-coalesce end $(date -u +%FT%TZ) uptime: $(uptime)" >> "$SUM"
cat "$SUM"
