#!/usr/bin/env bash
# BUG-106 (worker 109-J1): Miri SB and TB for the #[ignore] base-form models (M5) of tests::bug106_model and
# tests::rw19d_model (run with --ignored), in the dev container, after a `scripts/miri.sh` run has built the sysroot and
# the native library (same MIRIFLAGS as miri.sh). Form of C19d-miri-ignored.sh.
# Usage: scripts/dev.sh env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly bash /w/docs/audit/batches/A106/J1-miri-ignored.sh
set -uo pipefail
cd /w
export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
nat=/w/target/linux-nightly/native/libtrnative.so
for mode in sb tb; do
  tb=""; [ "$mode" = tb ] && tb="-Zmiri-tree-borrows"
  for t in bug106_model::b106_m5_base_direct_write bug106_model::b106_race_base_direct_write rw19d_model::m5_shared_whole_vs_field_write; do
    echo "=== $mode $t"
    MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat $tb" \
      timeout 600 cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --ignored --exact "tests::$t" 2>&1 \
      | grep -E '^test |test result|Undefined Behavior|data race|--> crates/libtransmission/src/tests/(bug106|rw19d)_model.rs' | head -12
  done
done
