#!/bin/bash
# HK-41 part b (C108-H41b): re-run named rw31f mutations at a forced k, one after another, INSIDE the Linux dev container.
# Each mutation diff is taken from the top of its recorded log (ci-logs/C100-S2m-mut-<id>.log or C100-S1b-mut-<id>.log, the
# lines from the first "diff --git" to the first line that is not diff text), applied alone with `patch -p1 --fuzz=3` to the
# three product files, the filter test is run with TR_TEST_DEADLINE_SCALE=$HM_K (default 4), and the three files are
# restored from copies taken at the start; at the end every file is compared with its copy. Result per mutation:
# KILLED (test rc != 0), SURVIVED (rc 0), APPLY-FAILED. Only these three product files are touched; no commit is made.
# Usage:
#   docker run -d --name swc-h41b-mut -v <worktree>:/w -v rusty-transmission-cargo-registry:/cargo -w /w \
#     --user "$(id -u):$(id -g)" -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup \
#     -e CARGO_TARGET_DIR=/w/target/linux -e HM_OUT=/w/ci-logs/C108-H41b-mutations rusty-transmission/dev:latest \
#     bash /w/docs/audit/batches/C100/hk41b-mutations.sh ; then `docker wait swc-h41b-mut`, `docker logs`, `docker rm`.
# HK-41 part c (C108-H41c): an 18th entry, COAL-M1, the ruled coalesce mutant (activate / push_activation wake whenever
# `polling` is set, ignoring wake_pending: ev_loop.rs `st.sched.wake_needed(true, None)` -> `... || st.sched.polling`, both
# places), made by a python edit (no recorded diff), killed by ev_loop_wakes_at_most_one_per_poll_return.
# Environment: HM_OUT (default /w/ci-logs/hk41b-mut), HM_K (default 4), HM_ONLY (space list of ids), HM_ARGS (extra args after the filter, e.g. `-- --nocapture --test-threads=1`).
set -u
OUT=${HM_OUT:-/w/ci-logs/hk41b-mut}
K=${HM_K:-4}
mkdir -p "$OUT/orig"
SRC=/w/crates/libtransmission/src
FILES="ev_loop.rs session_thread.rs timer_ev.rs"
for f in $FILES; do cp "$SRC/$f" "$OUT/orig/$f"; done
restore() { for f in $FILES; do cp "$OUT/orig/$f" "$SRC/$f"; done; }

# id | log of the diff | cargo test filter
SPECS=(
  "N-T6|C100-S2m-mut-N-T6|tests::rw31f_golden::thread_cases"
  "N-T7|C100-S2m-mut-N-T7|tests::rw31f_golden::thread_cases"
  "N-T8|C100-S2m-mut-N-T8|tests::rw31f_golden::thread_cases"
  "K10b|C100-S2m-mut-K10b|tests::rw31f_golden::thread_cases"
  "K10a|C100-S2m-mut-K10a|tests::rw31f_golden::thread_cases::t11"
  "N-T5|C100-S2m-mut-N-T5|tests::rw31f_golden::thread_cases::t5"
  "N-R2|C100-S2m-mut-N-R2|tests::rw31f_migrated::regress"
  "N-R3|C100-S2m-mut-N-R3|tests::rw31f_migrated::regress"
  "N-R12|C100-S2m-mut-N-R12|tests::rw31f_migrated::regress"
  "N-R14|C100-S2m-mut-N-R14|tests::rw31f_migrated::regress"
  "N-R7|C100-S2m-mut-N-R7|tests::rw31f_migrated::regress"
  "N-R8|C100-S2m-mut-N-R8|tests::rw31f_migrated::regress"
  "N-L6|C100-S1b-mut-N-L6|tests::rw31f_golden::loop_cases"
  "W23|C100-S1b-mut-W23|tests::rw31f_golden::loop_cases"
  "N-L8|C100-S1b-mut-N-L8|tests::rw31f_golden::loop_cases"
  "N-F1c|C100-S1b-mut-N-F1c|tests::rw31f_golden::loop_cases"
  "N-F1d|C100-S1b-mut-N-F1d|tests::rw31f_golden::loop_cases"
  "COAL-M1|python:M1|tests::rw31f_golden::ev_loop_unit::ev_loop_wakes_at_most_one_per_poll_return"
)

SUM=$OUT/summary.txt
echo "hk41b-mutations start $(date -u +%FT%TZ) k=$K uptime: $(uptime)" > "$SUM"
for spec in "${SPECS[@]}"; do
  IFS='|' read -r ID LOG FILTER <<< "$spec"
  if [ -n "${HM_ONLY:-}" ]; then case " $HM_ONLY " in *" $ID "*) ;; *) continue ;; esac; fi
  restore
  if [ "$LOG" = python:M1 ]; then
    if ! python3 - "$SRC/ev_loop.rs" > "$OUT/$ID.apply.log" 2>&1 <<'PY'
import sys
f = sys.argv[1]
s = open(f).read()
old = "st.sched.wake_needed(true, None)\n"
assert s.count(old) == 2, s.count(old)
open(f, "w").write(s.replace(old, "st.sched.wake_needed(true, None) || st.sched.polling\n"))
PY
    then echo "== $ID APPLY-FAILED (see $ID.apply.log)" >> "$SUM"; restore; continue; fi
    diff "$OUT/orig/ev_loop.rs" "$SRC/ev_loop.rs" > "$OUT/$ID.diff"
  else
  awk 'f && !/^(diff |index |--- |\+\+\+ |@@ |[ +\\-])/ {exit} /^diff --git/ {f=1} f {print}' "/w/ci-logs/$LOG.log" > "$OUT/$ID.diff"
  if ! patch -p1 --fuzz=3 --no-backup-if-mismatch -d /w < "$OUT/$ID.diff" > "$OUT/$ID.apply.log" 2>&1; then
    echo "== $ID APPLY-FAILED (see $ID.apply.log)" >> "$SUM"; restore; continue
  fi
  fi
  t0=$(date +%s)
  l0=$(uptime)
  TR_TEST_DEADLINE_SCALE=$K timeout 900 cargo test -p libtransmission --lib "$FILTER" ${HM_ARGS:-} > "$OUT/$ID.log" 2>&1
  rc=$?
  echo "$rc" > "$OUT/$ID.log.rc"
  restore
  if [ "$rc" -eq 0 ]; then res=SURVIVED; else res=KILLED; fi
  echo "== $ID filter $FILTER k=$K rc=$rc $res wall $(( $(date +%s) - t0 )) s" >> "$SUM"
  echo "   load start: $l0" >> "$SUM"
  echo "   load end:   $(uptime)" >> "$SUM"
  grep -E "rw31f k=|^test result|panicked at|^test .*FAILED" "$OUT/$ID.log" | sed 's/^/   /' | cut -c1-240 >> "$SUM"
done
clean=yes
for f in $FILES; do cmp -s "$OUT/orig/$f" "$SRC/$f" || clean=no; done
echo "files restored identical: $clean" >> "$SUM"
echo "hk41b-mutations end $(date -u +%FT%TZ) uptime: $(uptime)" >> "$SUM"
cat "$SUM"
[ "$clean" = yes ]
