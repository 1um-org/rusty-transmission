#!/bin/bash
# HK-41 part b item 2 (C108-H41b): which test kills which coalesce mutant, N runs each, INSIDE the Linux dev container
# (docker line as in hk41b-mutations.sh, HC_OUT in place of HM_OUT). Mutants on ev_loop.rs (restored from a copy at the end):
#   M1 (ruled): activate / push_activation wake whenever `polling` is set, ignoring wake_pending
#       (ev_loop.rs `st.sched.wake_needed(true, None)` -> `st.sched.wake_needed(true, None) || st.sched.polling`, both places)
#   M2: both producers wake on every activation (`{ let _ = st.sched.wake_needed(true, None); true }`)
# Tests: R = ev_loop_waker_coalescing_rule (deterministic, LoopSched::wake_needed), C = ev_loop_waker_coalesces_cross_thread_activations.
# Environment: HC_OUT (default /w/ci-logs/hk41b-coalesce), HC_RUNS (default 6).
set -u
OUT=${HC_OUT:-/w/ci-logs/hk41b-coalesce}
RUNS=${HC_RUNS:-6}
mkdir -p "$OUT/orig"
F=/w/crates/libtransmission/src/ev_loop.rs
cp "$F" "$OUT/orig/ev_loop.rs"
SUM=$OUT/summary.txt
echo "hk41b-coalesce start $(date -u +%FT%TZ) runs=$RUNS uptime: $(uptime)" > "$SUM"
R=tests::rw31f_golden::ev_loop_unit::ev_loop_waker_coalescing_rule
C=tests::rw31f_golden::ev_loop_unit::ev_loop_waker_coalesces_cross_thread_activations
for variant in M0 M1 M2; do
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
  cargo test -p libtransmission --lib --no-run > "$OUT/build-$variant.log" 2>&1
  echo "$variant: diff lines vs original: $(diff "$OUT/orig/ev_loop.rs" "$F" | grep -c '^>')" >> "$SUM"
  for tn in R C; do
    eval "T=\$$tn"
    pass=0; fail=0
    for n in $(seq 1 "$RUNS"); do
      cargo test -p libtransmission --lib "$T" -- --exact > "$OUT/$variant-$tn-$n.log" 2>&1 && pass=$((pass + 1)) || fail=$((fail + 1))
    done
    echo "$variant test $tn: $RUNS runs, $pass pass (mutant survives), $fail fail (mutant killed)" >> "$SUM"
  done
done
cp "$OUT/orig/ev_loop.rs" "$F"
cmp -s "$OUT/orig/ev_loop.rs" "$F" && echo "ev_loop.rs restored identical: yes" >> "$SUM"
echo "hk41b-coalesce end $(date -u +%FT%TZ) uptime: $(uptime)" >> "$SUM"
cat "$SUM"
