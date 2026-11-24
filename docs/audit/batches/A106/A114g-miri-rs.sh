#!/usr/bin/env bash
# A106 gate A114 (114-G3): TimerTest_repeatingStop alone, Stacked Borrows, 3 runs; label (head|base) is $1.
# In-container (/w = the worktree), env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly. Setup via scripts/miri.sh with no row selected.
set -uo pipefail
cd /w
MIRI_ONLY='^$' MIRI_JOBS=1 bash /w/scripts/miri.sh timer_test > /w/scratch/rs-setup-$1.log 2>&1
export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
export MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=/w/target/linux-nightly/native/libtrnative.so "
for n in 1 2 3; do
  timeout 300 cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact tests::timer_test::TimerTest_repeatingStop > /w/ci-logs/miri-A114g-rs-$1-$n.log 2>&1
  echo "$?" > /w/ci-logs/miri-A114g-rs-$1-$n.log.rc
done
