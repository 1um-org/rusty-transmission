#!/usr/bin/env bash
# BUG-98 (design review M3): Miri SB and TB for R98a, R98b, R98d over several seeds, in the dev container, after a
# `scripts/miri.sh` run has built the sysroot and the native library (same MIRIFLAGS as miri.sh).
# Usage: scripts/dev.sh env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly bash /w/docs/audit/batches/A106/BUG-98-miri-seeds.sh
set -uo pipefail
cd /w
export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
nat=/w/target/linux-nightly/native/libtrnative.so
for mode in sb tb; do
  tb=""; [ "$mode" = tb ] && tb="-Zmiri-tree-borrows"
  for seed in 1 2 3; do
    for t in r98a_flag_writes r98b_set_callback r98d_drop_of_the_timer; do
      echo "=== $mode seed=$seed $t"
      MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat $tb -Zmiri-seed=$seed" \
        timeout 600 cargo +"$NIGHTLY" miri test -p libtransmission --lib -- "tests::bug98_regress::$t" 2>&1 \
        | grep -E '^test |test result|Undefined Behavior' | head -4
    done
  done
done
