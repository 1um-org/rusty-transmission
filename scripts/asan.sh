#!/usr/bin/env bash
# Phase 4 U2: AddressSanitizer (+LeakSanitizer) over the daemon, utils and the test suites, in Docker.
# Usage: scripts/asan.sh build              build daemon+utils and all test binaries with -Zsanitizer=address
#        scripts/asan.sh smoke              build, then run scripts/smoke-webui.sh against the ASan binaries
#        scripts/asan.sh test [group ...]   run test binaries (groups: libtransmission modules, e.g.
#                                           tests::buffer_test or shim, plus 'others' for the other crates;
#                                           default: all)
# Env:   ASAN_JOBS=parallel test processes (default 4); ASAN_TEST_TIMEOUT=seconds per process (default 500)
#        ASAN_OPTIONS (default detect_leaks=1:abort_on_error=0:halt_on_error=0 is NOT used: the first
#        error aborts the process, which is what we want for a per-process verdict).
# Nightly pinned in docker/dev/Dockerfile; separate target dir target/linux-asan (stable cache untouched).
# Logs: ci-logs/asan-p4.log (summary), target/linux-asan/asan-out/ (per-process output).
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ -z "${IN_CONTAINER:-}" ]; then
  exec "$root/scripts/dev.sh" env IN_CONTAINER=1 CARGO_TARGET_DIR=/w/target/linux-asan \
    ASAN_JOBS="${ASAN_JOBS:-4}" ASAN_TEST_TIMEOUT="${ASAN_TEST_TIMEOUT:-500}" bash /w/scripts/asan.sh "$@"
fi
cd /w
mode="${1:-test}"; shift || true
tgt=aarch64-unknown-linux-gnu
T=/w/target/linux-asan
log=/w/ci-logs/asan-p4.log
out=$T/asan-out; mkdir -p "$out"
# Explicit --target keeps build scripts and proc-macros uninstrumented. C code of the sys crates is
# compiled with -fsanitize=address too (cc crate reads CFLAGS/CXXFLAGS), so heap errors in C show up.
export RUSTFLAGS="-Zsanitizer=address -Cforce-frame-pointers=yes -Cdebuginfo=1"
export CFLAGS="-fsanitize=address -fno-omit-frame-pointer -g"
export CXXFLAGS="$CFLAGS"
export RUSTDOCFLAGS="-Zsanitizer=address"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export ASAN_SYMBOLIZER_PATH=/usr/local/bin/llvm-symbolizer
export ASAN_OPTIONS="${ASAN_OPTIONS:-detect_leaks=1:detect_stack_use_after_return=1:strict_string_checks=1:symbolize=1}"
export LSAN_OPTIONS="${LSAN_OPTIONS:-report_objects=1:max_leaks=50}"
cg() { cargo +"$NIGHTLY" "$@"; }
say() { echo "$@" | tee -a "$log"; }

build() {
  say "=== asan build $(date -u +%FT%TZ) RUSTFLAGS='$RUSTFLAGS' CFLAGS='$CFLAGS'"
  # --bins also builds libtransmission's subprocess-test helper that tests::subprocess_test spawns
  cg build --target $tgt -p daemon -p utils -p libtransmission --bins 2>&1 | tail -5 | tee -a "$log"
  if [ "${PIPESTATUS[0]}" -ne 0 ]; then say "=== asan build FAILED (cargo build)"; exit 1; fi
  cg test --target $tgt --workspace --no-run --message-format=json 2>"$out/build-tests.err" \
    | python3 -I -c '
import sys, json
for l in sys.stdin:
    try: m = json.loads(l)
    except Exception: continue
    if m.get("reason") == "compiler-artifact" and m.get("profile", {}).get("test") and m.get("executable"):
        print(m["target"]["name"] + "\t" + m["executable"])' >"$out/test-bins.tsv"
  bt_rc=${PIPESTATUS[0]}
  tail -3 "$out/build-tests.err" | tee -a "$log"
  if [ "$bt_rc" -ne 0 ]; then say "=== asan build FAILED (cargo test --no-run)"; exit 1; fi
  say "test binaries: $(wc -l <"$out/test-bins.tsv")"
}

case "$mode" in
build) build ;;
smoke)
  build
  B=$T/$tgt/debug
  export ASAN_OPTIONS="$ASAN_OPTIONS:log_path=$out/smoke-asan"
  rm -f "$out"/smoke-asan.*
  IN_CONTAINER=1 BIN_DIR=$B bash /w/scripts/smoke-webui.sh 2>&1 | tee -a "$log"
  smoke_rc=${PIPESTATUS[0]}
  # A clean run writes no report files, so the glob may match nothing: that is a pass, not an error.
  shopt -s nullglob; reports=("$out"/smoke-asan.*); shopt -u nullglob
  say "--- ASan/LSan reports from the smoke run: ${#reports[@]}"
  for r in ${reports[@]+"${reports[@]}"}; do say "$r"; done
  if [ "$smoke_rc" -ne 0 ] || [ "${#reports[@]}" -gt 0 ]; then
    say "=== asan smoke FAIL: smoke rc=$smoke_rc, reports=${#reports[@]}"; exit 1
  fi
  say "=== asan smoke PASS"; exit 0
  ;;
test)
  [ -s "$out/test-bins.tsv" ] || build
  groups="${*:-ALL}"
  run_group() { # name  cargo-args...   (cargo sets cwd and env like a normal `cargo test`)
    n="$1"; shift; f="$out/test-${n//[:\/ ]/_}.txt"
    timeout "$ASAN_TEST_TIMEOUT" cargo +"$NIGHTLY" test --target aarch64-unknown-linux-gnu "$@" >"$f" 2>&1; rc=$?
    summ=$(grep "^test result" "$f" | tr '\n' ' ' | cut -c1-160); [ -n "$summ" ] || summ="no result line"
    kind=clean; grep -q "ERROR: AddressSanitizer" "$f" && kind="ASAN-ERROR"
    grep -q "ERROR: LeakSanitizer" "$f" && kind="${kind/clean/}+LEAK"
    [ $rc -eq 124 ] && kind="timeout"
    printf '%s\trc=%s\t%s\t%s\n' "$n" "$rc" "$kind" "$summ" | tee -a "$log"
    # a group passes only when its process exits 0 and no sanitizer report was printed
    [ "$rc" -eq 0 ] && [ "$kind" = clean ]
  }
  export -f run_group; export out log NIGHTLY; export ASAN_TEST_TIMEOUT="${ASAN_TEST_TIMEOUT:-500}"
  {
    # libtransmission: one process per module (a sanitizer error aborts the whole process).
    cg test --target $tgt -p libtransmission --lib -- --list 2>/dev/null | sed -n 's/: test$//p' \
      | sed -E 's/^(tests::[a-z_0-9]+|[a-z_0-9]+)::.*/\1/' | sort -u \
      | while read -r g; do
          if [ "$groups" = ALL ] || grep -qw -- "$g" <<<"$groups"; then printf '%s\0%s\0' "$g" "-p libtransmission --lib -- $g::"; fi
        done
    if [ "$groups" = ALL ] || grep -qw others <<<"$groups"; then
      for p in $(cargo metadata --no-deps --format-version 1 | python3 -I -c 'import sys,json;print(" ".join(p["name"] for p in json.load(sys.stdin)["packages"] if p["name"]!="libtransmission"))'); do
        printf '%s\0%s\0' "pkg:$p" "-p $p"
      done
    fi
    if [ "$groups" = ALL ] || grep -qw libtransmission-bins <<<"$groups"; then
      printf '%s\0%s\0' "libtransmission:non-lib" "-p libtransmission --bins --tests"
    fi
  } | tee "$out/groups.bin" | tr '\0' '\n' | paste - - >"$out/groups.tsv"
  if [ ! -s "$out/groups.bin" ]; then say "=== asan test FAILED: no test groups selected (test --list empty?)"; exit 1; fi
  say "=== asan test $(date -u +%FT%TZ): $(wc -l <"$out/groups.tsv") groups, ASAN_OPTIONS=$ASAN_OPTIONS"
  xargs -0 -n2 -P "${ASAN_JOBS:-4}" bash -c 'run_group "$0" $1' <"$out/groups.bin"
  ;;
*) echo "unknown mode $mode" >&2; exit 2 ;;
esac
