#!/usr/bin/env bash
# RW-19d (worker 107-C19d): Miri SB and TB for the #[ignore] models M1 and M5 of tests::rw19d_model (run with --ignored), in the
# dev container, after a `scripts/miri.sh` run has built the sysroot and the native library (same MIRIFLAGS as miri.sh).
# Usage: scripts/dev.sh env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly bash /w/docs/audit/batches/A106/C19d-miri-ignored.sh
set -uo pipefail
cd /w
export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
nat=/w/target/linux-nightly/native/libtrnative.so
for mode in sb tb; do
  tb=""; [ "$mode" = tb ] && tb="-Zmiri-tree-borrows"
  for t in m1_whole_mut_unlocked_vs_locked_read m5_shared_whole_vs_field_write; do
    echo "=== $mode $t"
    MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat $tb" \
      timeout 600 cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --ignored --exact "tests::rw19d_model::$t" 2>&1 \
      | grep -E '^test |test result|Undefined Behavior|--> crates/libtransmission/src/tests/rw19d_model.rs' | head -12
  done
done
