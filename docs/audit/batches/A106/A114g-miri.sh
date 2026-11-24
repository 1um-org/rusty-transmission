#!/usr/bin/env bash
# A106 gate A114 (worker 114-G3): Miri SB then TB over the cell's timer / loop / session-drop / shim-conc / model tests.
# In the dev container (cd /w), env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly, MIRI_JOBS, MIRI_TIMEOUT.
# Part 1: scripts/miri.sh per mode over the module list (default seed). Part 2: the #[ignore]d base-form models, per test
# (--ignored, form of J1-miri-ignored.sh). Part 3: bug108 many-seeds rows (form of R108c-ms.sh: h1 seeds 0..64, p3 seeds 0..64 rate 0.02).
set -uo pipefail
cd /w
M="timer_test bug95_regress bug98_regress bug98_panic_regress bug103_regress rw31f_ev_loop_unit rw31f_loop_cases rw31f_golden bug100_miri_model bug102_regress bug102b_regress shim::conc bug108_regress bug108_condvar_regress bug108_mutex_regress bug106_model rw19d_model"
L=/w/ci-logs
for mode in sb tb; do
  tbflag=""; tbenv=""
  if [ "$mode" = tb ]; then tbflag="-Zmiri-tree-borrows"; tbenv=1; res=/w/target/linux-nightly/miri-results-tb.tsv; else res=/w/target/linux-nightly/miri-results.tsv; fi
  rm -f "$res"
  MIRI_TREE="$tbenv" MIRI_ONLY=. MIRI_JOBS="${MIRI_JOBS:-4}" MIRI_TIMEOUT="${MIRI_TIMEOUT:-300}" bash /w/scripts/miri.sh $M > $L/miri-A114g-$mode.log 2>&1
  echo "$?" > $L/miri-A114g-$mode.log.rc
  cp "$res" $L/miri-A114g-$mode.tsv
  export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
  nat=/w/target/linux-nightly/native/libtrnative.so
  base="-Zmiri-disable-isolation -Zmiri-native-lib=$nat $tbflag"
  {
    for mod in bug106_model rw19d_model; do
      MIRIFLAGS="$base" cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --ignored --list 2>/dev/null | sed -n "s/: test\$//p" | grep "^tests::$mod::" | while read -r t; do
        echo "=== $mode ignored $t"
        MIRIFLAGS="$base" timeout 600 cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --ignored --exact "$t" 2>&1 | grep -E '^test |test result|Undefined Behavior|--> crates/libtransmission/src/tests/' | head -8
      done
    done
  } > $L/miri-A114g-$mode-ignored.log 2>&1
  echo "$?" > $L/miri-A114g-$mode-ignored.log.rc
  {
    h1="tests::bug108_regress::bug108_stack_promise_freed_after_get tests::bug108_regress::bug108_stack_promise_freed_after_poll"
    p3="tests::bug108_mutex_regress::bug108_mutex_freed_after_release tests::bug108_condvar_regress::bug108_condvar_freed_after_wait tests::bug108_condvar_regress::bug108_condvar_freed_after_wait_any"
    echo "=== $mode h1 seeds 0..64"
    MIRIFLAGS="$base -Zmiri-many-seeds=0..64" cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact $h1 > /w/scratch-seeds-h1-$mode.out 2>&1
    echo "rc=$?"; grep -E "FAILING SEED|test result" /w/scratch-seeds-h1-$mode.out | sort | uniq -c | head; grep -m1 "Undefined Behavior:" /w/scratch-seeds-h1-$mode.out | cut -c1-260
    echo "=== $mode p3 seeds 0..64 rate 0.02"
    MIRIFLAGS="$base -Zmiri-many-seeds=0..64 -Zmiri-preemption-rate=0.02" cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact $p3 > /w/scratch-seeds-p3-$mode.out 2>&1
    echo "rc=$?"; grep -E "FAILING SEED|test result" /w/scratch-seeds-p3-$mode.out | sort | uniq -c | head; grep -m1 "Undefined Behavior:" /w/scratch-seeds-p3-$mode.out | cut -c1-260
  } > $L/miri-A114g-$mode-seeds.log 2>&1
  echo "$?" > $L/miri-A114g-$mode-seeds.log.rc
done
echo done > $L/miri-A114g.done
