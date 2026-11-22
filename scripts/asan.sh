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
# Verdict per process: asan_verdict (below). ASAN_ALLOW (default docs/audit/asan-allow.txt) lists known rust-project leak sites.
# Check one saved output: scripts/asan.sh verdict FILE GROUP RC (host ok, no docker).
# Logs: ci-logs/asan-p4.log (summary), target/linux-asan/asan-out/ (per-process output).
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ASAN_ALLOW="${ASAN_ALLOW:-$root/docs/audit/asan-allow.txt}"
# Known rust-project leak sites (ASAN_ALLOW rows: <site-id><TAB><test group><TAB><site substring>).
asan_allowed() { # group key: exit 0 when a row names this group and its site is a substring of key
  AG="$1" AK="$2" awk -F'\t' '/^[ \t]*#/ || NF < 3 {next} $2 == ENVIRON["AG"] && index(ENVIRON["AK"], $3) > 0 {f = 1} END {exit !f}' "$ASAN_ALLOW"
}
# asan_verdict FILE GROUP RC: verdict for one test process. Fails on a sanitizer error, a timeout, a
# non-zero exit that LeakSanitizer does not explain alone, and on any leak class other than the accepted
# c-library / intentional-static (harness, harness-test, rust-project, other) unless the site is in ASAN_ALLOW (HK-45: harness and
# harness-test leaks are no longer accepted; a test owns and frees what it allocates).
# Prints the summary line plus one line per leak site it does not accept. Exit 0 pass, 1 fail.
asan_verdict() {
  local f="$1" n="$2" rc="$3" kind=clean ok=1 bad=0 asan=0 leak=0 nres_fail nres_ok classes detail summ cls key
  # HK-22b: counts summed over every "test result:" line (one per test executable), not the first 160 characters
  summ=$(awk '/^test result:/ {p += $4; fl += $6; ig += $8; k++} END {if (k) printf "%d passed; %d failed; %d ignored (%d result lines)", p, fl, ig, k}' "$f"); [ -n "$summ" ] || summ="no result line"
  grep -q "ERROR: AddressSanitizer" "$f" && asan=1
  grep -q "ERROR: LeakSanitizer" "$f" && leak=1
  nres_fail=$(grep -cE "^test result: FAILED|panicked at|^failures:" "$f" || true)
  nres_ok=$(grep -c "^test result: ok" "$f" || true)
  if [ "$rc" -eq 124 ]; then kind=timeout; ok=0
  elif [ "$asan" -eq 1 ]; then kind=ASAN-ERROR; ok=0
  elif [ "$rc" -ne 0 ]; then
    # a non-zero exit is explained by LeakSanitizer alone only when it reported leaks, every test result is ok and nothing panicked
    if [ "$leak" -eq 1 ] && [ "$nres_fail" -eq 0 ] && [ "$nres_ok" -gt 0 ]; then kind=LEAK-EXIT
    else kind=test-failed; ok=0; fi
  fi
  if [ "$leak" -eq 1 ]; then
    python3 -I "$root/scripts/asan-leaks.py" "$f" >"$f.leaks" 2>&1
    # class list; harness-test carries its leaked object count (LEAK(harness-test:N)), it is listed and, since HK-45, fails unless allowed (HK-19)
    classes=$(awk '/^== /{c=$2; sub(/:$/,"",c); if (!(c in seen)) {seen[c]=1; order[++k]=c} next} /^ *[0-9][0-9]* obj/{n[c]+=$1} END{for(i=1;i<=k;i++){c=order[i]; printf "%s%s%s", (i>1?",":""), c, (c=="harness-test" ? ":" n[c] : "")}}' "$f.leaks")
    [ -n "$classes" ] || { ok=0; kind="$kind+LEAK-UNCLASSIFIED"; }
    detail=$(awk '/^== /{c=$2; sub(/:$/,"",c); next} /^ *[0-9][0-9]* obj/{ if (c!="c-library" && c!="intentional-static") { k=$0; sub(/^.*file\(s\) +/,"",k); print c "\t" k } }' "$f.leaks")
    while IFS="$(printf '\t')" read -r cls key; do
      [ -n "$cls" ] || continue
      if asan_allowed "$n" "$key"; then echo "  allowed $cls (asan-allow.txt): $key"
      else bad=$((bad+1)); echo "  UNALLOWED $cls: $key"; fi
    done <<<"$detail"
    [ "$bad" -eq 0 ] || ok=0
    kind="$kind+LEAK($classes)"
  fi
  printf '%s\trc=%s\t%s\t%s\n' "$n" "$rc" "$kind" "$summ"
  [ "$ok" -eq 1 ]
}
if [ "${1:-}" = verdict ]; then shift; asan_verdict "$1" "$2" "$3"; exit $?; fi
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
# HK-22: ASan runs 2-15x slower and often under load: test wait-for deadlines (never intervals or asserted values) are scaled
export TR_TEST_DEADLINE_SCALE="${TR_TEST_DEADLINE_SCALE:-5}"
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
  run_group() { # name  selection words [-- libtest filter]; runs the prebuilt test executables directly (see pre-phase below)
    n="$1"; shift; f="$out/test-${n//[:\/ ]/_}.txt"
    spec="$*"; sel="${spec%% -- *}"; flt=""; case "$spec" in *" -- "*) flt="${spec#* -- }";; esac
    idx=$(awk -F'\t' -v s="$sel" '$1 == s {print $2}' "$out/sel.tsv")
    : >"$f"; rc=0
    # HK-22: quark_test is CPU-bound (100000 benc parses; 25-35 s quiet, over 500 s at load 40+): 3x the per-process timeout
    tmo="$ASAN_TEST_TIMEOUT"
    if [ "$n" = tests::quark_test ]; then tmo=$((ASAN_TEST_TIMEOUT * 3)); [ "$tmo" -le 1500 ] || tmo=1500; fi # capped: a raised ASAN_TEST_TIMEOUT cannot compound
    while IFS="$(printf '\t')" read -r dir exe; do
      [ -n "$exe" ] || continue
      (cd "$dir" && CARGO_MANIFEST_DIR="$dir" timeout "$tmo" "$exe" $flt) >>"$f" 2>&1; r=$?
      [ "$rc" -ne 0 ] || rc=$r
    done <"$out/exes/$idx.tsv"
    case "$n" in pkg:*) # doc tests of the package (no test executable); a package without a lib has none
      timeout "$ASAN_TEST_TIMEOUT" cargo +"$NIGHTLY" test --doc --target $tgt $sel >>"$f.doc" 2>&1; r=$?
      if [ "$r" -ne 0 ] && ! grep -q "no library targets found" "$f.doc"; then [ "$rc" -ne 0 ] || rc=$r; fi
      cat "$f.doc" >>"$f"; rm -f "$f.doc";;
    esac
    # verdict lines go to the log; the group's exit status is the verdict (xargs exits 123 if any group fails)
    vo=$(asan_verdict "$f" "$n" "$rc"); v=$?
    if [ "$v" -ne 0 ]; then
      # HK-22b: keep the failing group's per-process output (the fixed-name file under $out is truncated by every rerun)
      # next to $log (/w/ci-logs: the worktree, or the gate copy root; copy it out with the log), and name the first cause
      kept="/w/ci-logs/asan-fail-${n//[:\/ ]/_}-$(date -u +%Y%m%dT%H%M%SZ).txt"
      cp "$f" "$kept" 2>/dev/null && vo+=$'\n'"  kept $kept"
      pan=$(grep -v "no library targets found" "$f" | grep -m1 -A1 -E "panicked at|^error(\[|:)|ERROR: (Address|Leak)Sanitizer" | tr '\n' ' ' | cut -c1-240)
      [ -z "$pan" ] || vo+=$'\n'"  first panic: $pan"
    fi
    printf '%s\n' "$vo" | tee -a "$log"
    return "$v"
  }
  export -f run_group asan_verdict asan_allowed; export out log NIGHTLY root ASAN_ALLOW tgt; export ASAN_TEST_TIMEOUT="${ASAN_TEST_TIMEOUT:-500}"
  {
    # libtransmission: one process per module (a sanitizer error aborts the whole process).
    cg test --target $tgt -p libtransmission --lib -- --list 2>/dev/null | sed -n 's/: test$//p' \
      | sed -E 's/^(tests::[a-z_0-9]+|[a-z_0-9]+)::.*/\1/' | sort -u \
      | while read -r g; do
          # HK-45: libtest filters are substrings: a top-level module group (peer_io) must not also run tests::<x>_peer_io::..., so skip names where the module is not the path root
          xs=""; case "$g" in tests::*) ;; *) xs=" --skip ::$g:: --skip _$g::";; esac
          if [ "$groups" = ALL ] || grep -qw -- "$g" <<<"$groups"; then printf '%s\0%s\0' "$g" "-p libtransmission --lib -- $g::$xs"; fi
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
  # Pre-phase, serial: build every distinct cargo selection and record its test executables (manifest dir, path).
  # A cargo invocation in a parallel group relinks the test binary other groups are running (tr-libpsl-sys' build
  # script is dirty on every cargo run, which rebuilds libtransmission): the sanitizer symbolizer then fails with
  # "No such file", so the groups execute the prebuilt binaries directly and never call cargo for them.
  rm -rf "$out/exes"; mkdir -p "$out/exes"; : >"$out/sel.tsv"; i=0
  while read -r sel; do
    i=$((i+1))
    cg test --target $tgt $sel --no-run --message-format=json 2>>"$out/warmup.log" | python3 -I -c '
import sys, json, os
for l in sys.stdin:
    try: m = json.loads(l)
    except Exception: continue
    if m.get("reason") == "compiler-artifact" and m.get("profile", {}).get("test") and m.get("executable"):
        # HK-19: the whole-lib group (--bins --tests) runs bins and integration tests only; the lib unit-test
        # executable (kind lib) is run by the per-module groups (--lib -- <module>::)
        if "--bins" in sys.argv[1] and "lib" in m.get("target", {}).get("kind", []): continue
        print(os.path.dirname(m["manifest_path"]) + "\t" + m["executable"])' "$sel" >"$out/exes/$i.tsv"
    [ -s "$out/exes/$i.tsv" ] || say "no test executables for selection: $sel"
    printf '%s\t%s\n' "$sel" "$i" >>"$out/sel.tsv"
  done < <(tr '\0' '\n' <"$out/groups.bin" | paste - - | cut -f2 | sed 's/ -- .*//' | sort -u)
  xargs -0 -n2 -P "${ASAN_JOBS:-4}" bash -c 'run_group "$0" $1' <"$out/groups.bin"
  ;;
*) echo "unknown mode $mode" >&2; exit 2 ;;
esac
