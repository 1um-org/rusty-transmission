#!/usr/bin/env bash
# BUG-109 R109: Miri G0 + P98a/b, Stacked Borrows and Tree Borrows. In-container (cd /w), env CARGO_TARGET_DIR=/w/target/linux-nightly, IN_CONTAINER=1.
# Setup is the first half of scripts/miri.sh (sysroot, sys crates, native library); the child cases are not(miri).
set -uo pipefail
cd /w
export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
if [ ! -f "$MIRI_SYSROOT/.hk14-ok-$NIGHTLY" ]; then
  sd=/w/target/linux-nightly/miri-setup-cwd; mkdir -p "$sd/.cargo"
  printf '[source.crates-io]\nreplace-with = "vendored-sources"\n[source.vendored-sources]\ndirectory = "/w/vendor-miri"\n[net]\noffline = true\n' >"$sd/.cargo/config.toml"
  (cd "$sd" && cargo +"$NIGHTLY" miri setup) || { echo "miri sysroot build failed"; exit 2; }
  touch "$MIRI_SYSROOT/.hk14-ok-$NIGHTLY"
fi
cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --list >/dev/null 2>&1
nat=/w/target/linux-nightly/native; mkdir -p "$nat"
b=/w/target/linux-nightly/miri/aarch64-unknown-linux-gnu/debug/build
libs="$(ls $b/tr-*/*/out/lib*.a)"
gcc -shared -fPIC -O1 -o "$nat/libtrnative.so" -x c /w/scripts/miri-native/shims.c -x none \
  -Wl,--whole-archive $libs -Wl,--no-whole-archive -lstdc++ -lpthread -ldl || { echo "native lib build failed"; exit 2; }
L=docs/audit/batches/A106
T="tests::bug109_regress::g0_guard_sets_during_an_unwind_in_default_mode tests::bug98_panic_regress::p98a_drop_of_a_timer_whose_callback_panicked tests::bug98_panic_regress::p98b_handle_drop_after_a_panicking_callback"
export MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat/libtrnative.so"
cargo +"$NIGHTLY" miri test -p libtransmission --lib --no-run >/dev/null 2>&1
cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact $T > $L/R109-miri-sb.log 2>&1; echo "SB rc $?"
export MIRIFLAGS="$MIRIFLAGS -Zmiri-tree-borrows"
cargo +"$NIGHTLY" miri test -p libtransmission --lib --no-run >/dev/null 2>&1
cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact $T > $L/R109-miri-tb.log 2>&1; echo "TB rc $?"
