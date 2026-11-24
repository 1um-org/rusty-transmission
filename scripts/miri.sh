#!/usr/bin/env bash
# Phase 4 U2: Miri over the carried list (docs/phase4/miri-list.md), in Docker.
# Usage: scripts/miri.sh [module ...]   (default: every module the list names; a name with :: such as bandwidth::p6_bandwidth_tests is a path prefix from the crate root)
# Env:   MIRI_ONLY / MIRI_SKIP=regex on test names; MIRI_JOBS=parallel Miri processes (default 6); MIRI_TIMEOUT=seconds per test (default 300); MIRI_TREE=1 adds -Zmiri-tree-borrows.
# Runs each test in its own Miri process (an unsupported foreign call aborts the whole process),
# classifies the outcome, writes target/linux-nightly/miri-results.tsv and appends to ci-logs/miri-p4.log.
# Re-executes itself inside the dev container with a separate target dir (stable cache untouched).
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ -z "${IN_CONTAINER:-}" ]; then
  exec "$root/scripts/dev.sh" env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-nightly \
    MIRI_TIMEOUT="${MIRI_TIMEOUT:-300}" MIRI_TREE="${MIRI_TREE:-}" MIRI_EXTRA="${MIRI_EXTRA:-}" MIRI_ONLY="${MIRI_ONLY:-.}" MIRI_SKIP="${MIRI_SKIP:-}" MIRI_JOBS="${MIRI_JOBS:-6}" bash /w/scripts/miri.sh "$@"
fi
cd /w
T="${MIRI_TIMEOUT:-300}"
# Test modules named by docs/phase4/miri-list.md (column "Test(s)"), in tests::<module>:: form.
DEFAULT_MODULES="announcer_udp_test dht_test announcer_test completion_test lpd_test handshake_test
buffer_test clients_test session_alt_speeds_test torrent_metainfo_test makemeta_test api_compat_test
peer_mgr_wishlist_test peer_msgs_test torrents_test rpc_test torrent_test torrent_queue_test
torrent_files_test move_test open_files_test web_test ip_cache_test watchdir_test session_test
settings_test rename_test resume_test"
MODULES="${*:-$DEFAULT_MODULES}"
# Native library for -Zmiri-native-lib (Miri takes ONE library and only resolves symbols defined in it):
# the sys crates' static archives (plain C: libb64, libdeflate, crcany, wildmat, libpsl, ...) plus
# forwarding shims (scripts/miri-native/shims.c) for libcurl/OpenSSL calls with plain arguments.
# Calls that make native code call back into Rust (libcurl callbacks, libutp, libdht) stay
# unsupported: Miri cannot run those, and the test is then classified not runnable (FFI).
# Miri sysroot (std built from the nightly rust-src). Its crates.io deps (library/Cargo.lock: cfg-if 1.0.4, cc 1.4.3, ...)
# differ from the workspace's vendor/, so it is built offline from its own copy, vendor-miri/ (HK-14; regenerate with
# `cargo +$NIGHTLY vendor --locked --manifest-path <rust-src>/library/Cargo.toml vendor-miri` when NIGHTLY changes).
# The setup runs from a scratch cwd whose .cargo/config.toml replaces crates-io with vendor-miri/ (cargo reads config by cwd).
export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
if [ ! -f "$MIRI_SYSROOT/.hk14-ok-$NIGHTLY" ]; then
  sd=/w/target/linux-nightly/miri-setup-cwd; mkdir -p "$sd/.cargo"
  printf '[source.crates-io]\nreplace-with = "vendored-sources"\n[source.vendored-sources]\ndirectory = "/w/vendor-miri"\n[net]\noffline = true\n' >"$sd/.cargo/config.toml"
  (cd "$sd" && cargo +"$NIGHTLY" miri setup) || { echo "miri sysroot build failed"; exit 2; }
  touch "$MIRI_SYSROOT/.hk14-ok-$NIGHTLY"
fi
cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --list >/dev/null 2>&1   # ensures the sys crates are built
nat=/w/target/linux-nightly/native; mkdir -p "$nat"
b=/w/target/linux-nightly/miri/aarch64-unknown-linux-gnu/debug/build
libs="$(ls $b/tr-*/*/out/lib*.a)"
gcc -shared -fPIC -O1 -o "$nat/libtrnative.so" -x c /w/scripts/miri-native/shims.c -x none \
  -Wl,--whole-archive $libs -Wl,--no-whole-archive -lstdc++ -lpthread -ldl || { echo "native lib build failed"; exit 2; }
# -Zmiri-disable-isolation: tests use the real filesystem, clock, environment and (libc) getpid.
export MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat/libtrnative.so ${MIRI_TREE:+-Zmiri-tree-borrows} ${MIRI_EXTRA:-}"
# Warm the test build under the final MIRIFLAGS before the parallel runs: on a clean target dir the parallel Miri processes
# otherwise rebuild the same dependency rlibs at once and some fail with "extern location ... does not exist" (HK-14).
cargo +"$NIGHTLY" miri test -p libtransmission --lib --no-run >/dev/null 2>&1
out=/w/target/linux-nightly/miri-out; mkdir -p "$out"
res=/w/target/linux-nightly/miri-results${MIRI_TREE:+-tb}.tsv; : >>"$res"   # appended across runs (a foreground run is capped at 10 min); rm it for a fresh pass
log=/w/ci-logs/miri-p4.log
{ echo "=== miri.sh $(date -u +%FT%TZ) MIRIFLAGS='$MIRIFLAGS' timeout=${T}s"; cargo +"$NIGHTLY" miri --version; } | tee -a "$log"

cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --list 2>/dev/null | sed -n 's/: test$//p' >"$out/all.txt"
wc -l <"$out/all.txt"
run_one() {
  t="$1"; f="$out/${t//::/__}.txt"
  timeout "$T" cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact "$t" >"$f" 2>&1
  rc=$?
  if [ $rc -eq 124 ]; then cls="timeout"
  elif grep -q "^error: memory leaked\|^error: the evaluated program leaked memory" "$f"; then
    # HK-37: Miri's end-of-run leak check fires after "test result: ok", so the leak check comes before the clean mark.
    cls="leak: $(grep -m1 -o 'memory leaked: .*' "$f" | head -c 120)"
  elif [ $rc -eq 0 ] && grep -q "test result: ok. 1 passed" "$f"; then cls="clean"
  elif grep -q "^test .*error: Undefined Behavior\|^error: Undefined Behavior" "$f"; then
    cls="UB: $(grep -m1 -o 'Undefined Behavior: .*' "$f" | sed 's/Undefined Behavior: //') @ $(awk '/error: Undefined Behavior/{p=1} p&&/-->/{print $2; exit}' "$f")"
  elif grep -q "0 passed; 0 failed; 1 ignored" "$f"; then cls="ignored"
  elif grep -q "can't call foreign function" "$f"; then
    cls="ffi: $(grep -m1 -o "foreign function \`[^\`]*\`" "$f" | sed 's/foreign function //')"
  elif grep -q "unsupported operation" "$f"; then
    cls="unsupported: $(grep -m1 'unsupported operation' "$f" | sed 's/.*unsupported operation: //')"
  elif grep -q "test result: FAILED" "$f"; then cls="test-failed"
  else cls="other (rc=$rc)"; fi
  printf '%s\t%s\n' "$t" "$cls" >>"$res"
  printf '%s\t%s\n' "$t" "$cls" >>"$log"
  # HK-37: the failing row keeps the whole per-test output ($f is also kept in $out); head -80 hid assertion lines after line 80.
  case "$cls" in UB*|leak*|other*|test-failed|timeout) { echo "--- full output: $t (file: $f)"; cat "$f"; } >>"$log";; esac
}
export -f run_one; export out res log T NIGHTLY MIRIFLAGS
start=$(wc -l <"$res")   # rows of this run start after this line (the results file is appended across runs)
for m in $MODULES; do
  # a name containing :: is a path prefix from the crate root (bandwidth::p6_bandwidth_tests); a plain name is tests::<name>::
  case "$m" in *::*) pfx="${m%::}::";; *) pfx="tests::${m}::";; esac
  awk -v p="$pfx" -v m="${m%::}" 'index($0,p)==1 || $0==m' "$out/all.txt" | grep -E "${MIRI_ONLY:-.}" | grep -vE "${MIRI_SKIP:-^\$}"; done \
  | xargs -P "${MIRI_JOBS:-6}" -I{} bash -c 'run_one {}'
xrc=$?
echo "=== summary" | tee -a "$log"
cut -f2 "$res" | sed 's/:.*//;s/ (rc.*//' | sort | uniq -c | tee -a "$log"
# this run's rows only (the results file is appended across runs). Known sites (MIRI_ALLOW) are listed as KNOWN, not counted.
allow="${MIRI_ALLOW:-/w/docs/audit/miri-allow.txt}"
bad=0; known=0
while IFS=$'\t' read -r t cls; do
  case "$cls" in UB*|leak*|other*|test-failed|timeout) ;; *) continue ;; esac
  id=""
  if [ -f "$allow" ]; then
    id=$(awk -F'\t' -v t="$t" -v c="$cls" '$0 !~ /^#/ && NF>=2 { q = ($2 ~ /::/) ? $2 : "tests::" $2; if ((t==q || index(t,q "::")==1) && ($3=="" || index(c,$3)==1)) {print $1; exit} }' "$allow")
  fi
  if [ -n "$id" ]; then known=$((known+1)); echo "KNOWN($id): $t [$cls]" | tee -a "$log"; continue; fi
  bad=$((bad+1)); echo "FAIL: $t [$cls]" | tee -a "$log"
done < <(tail -n +$((start+1)) "$res")
echo "=== miri run: failing rows=$bad known=$known xargs_rc=$xrc" | tee -a "$log"
[ "$bad" -eq 0 ] && [ "$xrc" -eq 0 ]
