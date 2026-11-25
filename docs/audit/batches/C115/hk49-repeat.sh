#!/usr/bin/env bash
# HK-49: run SessionTest_rw20c_udp_timeout_completes_inside_upkeep N times under ASan (form of scripts/asan.sh).
# Usage (from the worktree root): docs/audit/batches/C115/hk49-repeat.sh [N]     N default 100
# Env:   GROUP=1  run the whole tests::rw20c_regress group per iteration (shared process clock, as in the gate)
# Builds once, then runs the prebuilt libtransmission lib test executable N times; exit 1 on any failed run.
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
N="${1:-100}"
if [ -z "${IN_CONTAINER:-}" ]; then
  exec "$root/scripts/dev.sh" env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-asan GROUP="${GROUP:-}" TEST="${TEST:-}" \
    bash /w/docs/audit/batches/C115/hk49-repeat.sh "$N"   # TEST (env) picks the test filter, see below
fi
cd /w
tgt=aarch64-unknown-linux-gnu
export RUSTFLAGS="-Zsanitizer=address -Cforce-frame-pointers=yes -Cdebuginfo=1"
export CFLAGS="-fsanitize=address -fno-omit-frame-pointer -g"
export CXXFLAGS="$CFLAGS"
export RUSTDOCFLAGS="-Zsanitizer=address"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export ASAN_SYMBOLIZER_PATH=/usr/local/bin/llvm-symbolizer
export ASAN_OPTIONS="detect_leaks=1:detect_stack_use_after_return=1:strict_string_checks=1:symbolize=1"
export TR_TEST_DEADLINE_SCALE="${TR_TEST_DEADLINE_SCALE:-5}"
export LSAN_OPTIONS="report_objects=1:max_leaks=50"
mkdir -p /w/target/linux-asan
echo "=== build $(date -u +%FT%TZ) head=$(git rev-parse --short HEAD 2>/dev/null)"
json=$(cargo +"$NIGHTLY" test --target $tgt -p libtransmission --lib --no-run --message-format=json 2>/w/target/linux-asan/hk49-build.err)
brc=$?
if [ "$brc" -ne 0 ]; then tail -20 /w/target/linux-asan/hk49-build.err; echo "BUILD FAILED rc=$brc"; exit 2; fi
exe=$(printf '%s\n' "$json" | python3 -I -c '
import sys, json
for l in sys.stdin:
    try: m = json.loads(l)
    except Exception: continue
    if m.get("reason") == "compiler-artifact" and m.get("profile", {}).get("test") and m.get("executable") and "lib" in m["target"]["kind"]:
        print(m["executable"])')
[ -n "$exe" ] || { echo "no test executable"; exit 2; }
dir=/w/crates/libtransmission
if [ -n "${GROUP:-}" ]; then flt="tests::rw20c_regress::"; else flt="${TEST:-rw20c_udp_timeout_completes_inside_upkeep}"; fi
echo "exe=$exe filter=$flt N=$N"
fails=0; i=0; out=/w/target/linux-asan/hk49-run.txt
while [ "$i" -lt "$N" ]; do
  i=$((i+1))
  (cd "$dir" && CARGO_MANIFEST_DIR="$dir" timeout 500 "$exe" $flt) >"$out" 2>&1; rc=$?
  if [ "$rc" -ne 0 ]; then
    fails=$((fails+1))
    echo "--- run $i FAILED rc=$rc (load $(cut -d' ' -f1 /proc/loadavg))"
    grep -E "rw20c_regress.rs:[0-9]+|panicked at|ERROR: (Address|Leak)Sanitizer|^test .*FAILED|events|Expected|Which is|Value of|Actual" "$out" | head -20
  fi
done
echo "=== summary: runs=$N failures=$fails"
[ "$fails" -eq 0 ]
