#!/usr/bin/env bash
# AS2: BUG-107 daemon tests under AddressSanitizer, repeated 50 times. Runs INSIDE the container only:
#   scripts/dev.sh bash /w/docs/audit/batches/A106/AS2-bug107-repeat.sh
# Build env is the one scripts/asan.sh uses (same RUSTFLAGS, CFLAGS, ASAN_OPTIONS, TR_TEST_DEADLINE_SCALE,
# LSAN_OPTIONS, target dir target/linux-asan, nightly $NIGHTLY from the image). The daemon bug107 test binary is
# built once, then its executable runs 50 times; a run counts as a failure when its rc is non-zero or its output has
# an AddressSanitizer or LeakSanitizer line; a run with a LeakSanitizer line counts as a leak.
set -u
cd /w
NIGHTLY="${NIGHTLY:-nightly-2026-11-10}"
tgt=aarch64-unknown-linux-gnu
T=/w/target/linux-asan
out=/w/target/linux-asan/as2-bug107
mkdir -p "$out"
export RUSTFLAGS="-Zsanitizer=address -Cforce-frame-pointers=yes -Cdebuginfo=1"
export CFLAGS="-fsanitize=address -fno-omit-frame-pointer -g"
export CXXFLAGS="$CFLAGS"
export RUSTDOCFLAGS="-Zsanitizer=address"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export ASAN_SYMBOLIZER_PATH=/usr/local/bin/llvm-symbolizer
export ASAN_OPTIONS="detect_leaks=1:detect_stack_use_after_return=1:strict_string_checks=1:symbolize=1"
export TR_TEST_DEADLINE_SCALE=5
export LSAN_OPTIONS="report_objects=1:max_leaks=50"
export CARGO_TARGET_DIR="$T"

# Build once: the daemon bug107 test binary, under ASan.
cargo +"$NIGHTLY" test --target $tgt -p daemon --test bug107_session_thread --no-run --message-format=json 2>"$out/build.err" \
  | python3 -I -c '
import sys, json
for l in sys.stdin:
    try: m = json.loads(l)
    except Exception: continue
    if m.get("reason") == "compiler-artifact" and m.get("profile", {}).get("test") and m.get("executable"):
        print(m["executable"])' >"$out/exe.txt"
build_rc=${PIPESTATUS[0]}
tail -3 "$out/build.err"
if [ "$build_rc" -ne 0 ] || [ "$(wc -l <"$out/exe.txt")" -ne 1 ]; then
  echo "=== AS2 build FAILED (rc=$build_rc, executables: $(wc -l <"$out/exe.txt"))"
  exit 1
fi
exe="$(cat "$out/exe.txt")"
echo "=== AS2 built: $exe"

fail=0
leak=0
for i in $(seq 1 50); do
  log="$out/run-$i.log"
  "$exe" >"$log" 2>&1
  rc=$?
  has_asan=0; has_leak=0
  grep -q "ERROR: AddressSanitizer" "$log" && has_asan=1
  grep -q "ERROR: LeakSanitizer" "$log" && has_leak=1
  res=$(grep -E "^test result:" "$log" | tail -1)
  bad=0
  if [ "$rc" -ne 0 ] || [ "$has_asan" -eq 1 ] || [ "$has_leak" -eq 1 ]; then bad=1; fail=$((fail + 1)); fi
  if [ "$has_leak" -eq 1 ]; then leak=$((leak + 1)); fi
  echo "run $i rc=$rc asan=$has_asan leak=$has_leak bad=$bad ${res:-no result line} load=$(cut -d' ' -f1 /proc/loadavg)"
done
echo "runs 50 fail $fail leak $leak"
