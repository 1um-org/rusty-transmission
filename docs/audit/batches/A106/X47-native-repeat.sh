#!/usr/bin/env bash
# X47 part 1: tests::timer_test::TimerTest_repeatingStop alone, native, 1000 runs from one built test binary.
# Runs INSIDE the container only (/w = the worktree):
#   scripts/dev.sh bash /w/docs/audit/batches/A106/X47-native-repeat.sh
# The libtransmission lib test binary is built once; each run executes it with --exact and records its rc.
# A run counts as a failure when its rc is non-zero. Prints "runs 1000 fail N".
set -u
cd /w
NIGHTLY="${NIGHTLY:-nightly-2026-11-10}"
out=/w/target/linux/x47
mkdir -p "$out"
export CARGO_TARGET_DIR=/w/target/linux
cargo test -p libtransmission --lib --no-run --message-format=json 2>"$out/build.err" >"$out/build.json"
build_rc=$?
tail -3 "$out/build.err"
exe="$(grep -o '"executable":"[^"]*/libtransmission-[0-9a-f]*"' "$out/build.json" | tail -1 | cut -d'"' -f4)"
if [ "$build_rc" -ne 0 ] || [ -z "$exe" ]; then
  echo "=== X47 build FAILED (rc=$build_rc, exe='$exe')"
  exit 1
fi
echo "=== X47 built: $exe"
fail=0
for i in $(seq 1 1000); do
  "$exe" --exact tests::timer_test::TimerTest_repeatingStop >"$out/run.log" 2>&1
  rc=$?
  echo "run $i rc=$rc load=$(cut -d' ' -f1 /proc/loadavg)"
  if [ "$rc" -ne 0 ]; then
    fail=$((fail + 1))
    cat "$out/run.log"
  fi
done
echo "runs 1000 fail $fail"
[ "$fail" -eq 0 ]
