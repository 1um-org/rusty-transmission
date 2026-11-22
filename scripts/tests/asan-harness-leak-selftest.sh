#!/bin/sh
# HK-45 self-test: scripts/asan.sh no longer accepts the `harness` and `harness-test` leak classes. Runs the real `asan.sh verdict`
# function on fixture outputs (no build, no container): a planted harness-test leak record (a test body that leaks) and a planted
# harness (gtest shim) one make the verdict FAIL ("UNALLOWED"), a c-library record still passes, and a harness-test record with an
# asan-allow row for its group still passes (printed as "allowed"). Source tree for the classifier: scripts/tests/asan-leaks-src.
# Optional $1: path of the asan.sh to test (default: the one next to this directory). Exit non-zero on any mismatch.
d=$(cd "$(dirname "$0")" && pwd)
script=${1:-$d/../asan.sh}
tmp=${TMPDIR:-/tmp}/asan-hl-st.$$
mkdir -p "$tmp" || exit 1
export ASAN_SRC_ROOT=$d/asan-leaks-src
unset ASAN_SRC_MANIFEST
rc_all=0
HDR="running 1 test
test tests::foo_test::leaky_body ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
==1==ERROR: LeakSanitizer: detected memory leaks
"
# the records: harness-test (fixture: foo_test.rs leaky_body), harness (shim/gtest.rs), c-library (libevent, no project frame)
HT="Direct leak of 4096 byte(s) in 1 object(s) allocated from:
    #0 0x1000 in malloc (/w/x+0x1)
    #1 0x1001 in __rust_alloc /rustc/abc/library/alloc/src/alloc.rs:100:9
    #2 0x1002 in libtransmission::tests::foo_test::leaky_body /w/crates/libtransmission/src/tests/foo_test.rs:42:9
    #3 0x1003 in core::ops::function::FnOnce::call_once /rustc/abc/library/core/src/ops/function.rs:250:5
"
H="Direct leak of 96 byte(s) in 3 object(s) allocated from:
    #0 0x1000 in malloc (/w/x+0x1)
    #1 0x1001 in __rust_alloc /rustc/abc/library/alloc/src/alloc.rs:100:9
    #2 0x1002 in libtransmission::shim::gtest::begin /w/crates/libtransmission/src/shim/gtest.rs:605:13
    #3 0x1003 in libtransmission::tests::foo_test::some_case /w/crates/libtransmission/src/tests/foo_test.rs:20:5
"
C="Direct leak of 64 byte(s) in 1 object(s) allocated from:
    #0 0x1000 in malloc (/w/x+0x1)
    #1 0x1001 in evbuffer_new /w/target/linux-asan/build/libevent/buffer.c:10:5
"
# intentional-static: a process-lifetime static (OnceLock::get_or_init frame under a production file, log.rs:10 is outside any test range)
S="Direct leak of 128 byte(s) in 1 object(s) allocated from:
    #0 0x1000 in malloc (/w/x+0x1)
    #1 0x1001 in __rust_alloc /rustc/abc/library/alloc/src/alloc.rs:100:9
    #2 0x1002 in libtransmission::log::global::get_or_init /w/crates/libtransmission/src/log.rs:10:9
"
check() { # name want(pass|fail) group allowfile record
  printf '%s%s\n' "$HDR" "$5" >"$tmp/$1.txt"
  out=$(ASAN_ALLOW="$4" bash "$script" verdict "$tmp/$1.txt" "$3" 1); rc=$?
  rm -f "$tmp/$1.txt" "$tmp/$1.txt.leaks"
  echo "--- $1 (group $3): rc=$rc"; echo "$out"
  if [ "$2" = fail ] && [ $rc -ne 0 ] && echo "$out" | grep -q 'UNALLOWED'; then echo "ok: $1 fails as required"
  elif [ "$2" = pass ] && [ $rc -eq 0 ]; then echo "ok: $1 passes as required"
  else echo "FAIL: $1 expected $2"; rc_all=1; fi
}
: >"$tmp/allow-empty.txt"
printf 'HK45-selftest\ttests::foo_test\tleaky_body\n' >"$tmp/allow-row.txt"
check harness-test-planted fail tests::foo_test "$tmp/allow-empty.txt" "$HT"
check harness-planted fail tests::foo_test "$tmp/allow-empty.txt" "$H"
check c-library pass tests::foo_test "$tmp/allow-empty.txt" "$C"
check intentional-static pass tests::foo_test "$tmp/allow-empty.txt" "$S"
check harness-test-with-row pass tests::foo_test "$tmp/allow-row.txt" "$HT"
check harness-test-row-other-group fail tests::bar_test "$tmp/allow-row.txt" "$HT"
rm -f "$tmp/allow-empty.txt" "$tmp/allow-row.txt"; rmdir "$tmp"
[ $rc_all -eq 0 ] && echo "asan-harness-leak selftest ok (harness and harness-test fail, c-library and intentional-static pass, an allow row still allows)"
exit $rc_all
