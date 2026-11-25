#!/usr/bin/env bash
# X47 part 2 (scratch branch A106-X47scratch, never landed): TimerTest_repeatingStop alone under Miri SB with the X47 trace lines,
# up to 10 runs, stops at the first failing run. In the dev container (/w = the worktree), env IN_CONTAINER=1, CARGO_TARGET_DIR=/w/target/linux-nightly.
# Run logs: /w/target/linux-nightly/x47/trace-<n>.log (+ .rc).
set -uo pipefail
cd /w
out=/w/target/linux-nightly/x47
mkdir -p "$out"
MIRI_ONLY='^$' MIRI_JOBS=1 bash /w/scripts/miri.sh timer_test > "$out/setup.log" 2>&1
export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
export MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=/w/target/linux-nightly/native/libtrnative.so "
for n in 1 2 3 4 5 6 7 8 9 10; do
  timeout 300 cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact tests::timer_test::TimerTest_repeatingStop > "$out/trace-$n.log" 2>&1
  rc=$?
  echo "$rc" > "$out/trace-$n.log.rc"
  echo "run $n rc=$rc load=$(cut -d' ' -f1 /proc/loadavg)"
  if [ "$rc" -ne 0 ]; then
    echo "first failure at run $n"
    exit 0
  fi
done
echo "no failure in 10 runs"
