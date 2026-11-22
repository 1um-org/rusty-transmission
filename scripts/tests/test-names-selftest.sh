#!/usr/bin/env bash
# HK-34 regression test for scripts/test-names.py (pairing of names and binaries in merged logs).
#
# Feeds the two real logs where cargo's stderr headers overtook stdout (C87s: 2 false misses, A95g: 1)
# plus their base logs, read in place from ci-logs/, and the fixtures in tools/test-names/.
#   scripts/tests/test-names-selftest.sh            # tests scripts/test-names.py
#   TEST_NAMES=/path/old.py scripts/tests/test-names-selftest.sh   # tests another copy (must sit
#                                                   # in a scripts/ dir next to tools/test-names)
#   CI_LOGS=/path/to/ci-logs                        # default: <main checkout>/ci-logs
# rc 0 = all pass, rc 1 = a check failed, rc 2 = logs not found.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
tn="${TEST_NAMES:-$root/scripts/test-names.py}"
logs="${CI_LOGS:-$(cd "$(git -C "$root" rev-parse --git-common-dir)/.." && pwd)/ci-logs}"
fx="$root/tools/test-names"
for f in ci-B92 ci-C87s ci-B95g2 ci-A95g; do
  [ -f "$logs/$f.log" ] || { echo "SKIP: $logs/$f.log not found"; exit 2; }
done
rc=0
check() { # check "msg" cond-rc
  if [ "$2" -eq 0 ]; then echo "PASS $1"; else echo "FAIL $1"; rc=1; fi
}
run() { python3 -I "$tn" "$@"; }

# 1. the script's own fixtures
out="$(run --self-test)"; r=$?
echo "$out" | grep '^FAIL' ; check "script --self-test rc 0 (rc=$r)" "$r"

# 2. every fixture still parses (their output was byte-identical before and after HK-34, checked by hand)
declare -a want=(
  "a78p-interleaved.log" "collision-ignored.log" "collision.log" "g0b-serializer.log"
  "spaces.log" "status-header.log" "unresolved.log")
for f in "${want[@]}"; do
  run "$fx/$f" >/dev/null 2>&1; check "fixture $f parses (rc $?)" $?
done

# 3. real logs: comparison against the base must report no missing name
cmp_one() { # base new expected-names-parsed expected-not_ok
  local o r
  o="$(run --base "$logs/$1.log" --new "$logs/$2.log")"; r=$?
  echo "$o" | grep -E '^(MISSING|base=)'
  check "$2 vs $1: rc 0 (rc=$r)" "$r"
  echo "$o" | grep -q '^MISSING' ; check "$2 vs $1: no MISSING line" $((! $?))
  echo "$o" | grep -q "^base=$3 new=$4 missing=0 not_ok=$5\$"; check "$2 vs $1: base=$3 new=$4 missing=0 not_ok=$5" $?
}
cmp_one ci-B92 ci-C87s 1876 1885 2
cmp_one ci-B95g2 ci-A95g 2147 2166 3

# 4. names parsed per log (unchanged by the fix) and the three formerly missing names are ok in
#    their own binary
parsed() { run "$logs/$1.log" | grep -c -E '^(ok|FAILED|ignored|conflict|unresolved) '; }
for p in "ci-B92 1876" "ci-B95g2 2147" "ci-C87s 1885" "ci-A95g 2166"; do
  set -- $p; n="$(parsed "$1")"; [ "$n" -eq "$2" ]; check "$1: $2 names parsed (got $n)" $?
done
run "$logs/ci-C87s.log" | grep -q '^ok tr-libutp-sys/link \[tests/link.rs\] init_set_callback_userdata_destroy$'
check "C87s: init_set_callback_userdata_destroy ok in tr-libutp-sys/link" $?
run "$logs/ci-C87s.log" | grep -q '^ok tr-wildmat-sys/link \[tests/link.rs\] matches$'
check "C87s: matches ok in tr-wildmat-sys/link" $?
run "$logs/ci-A95g.log" | grep -q '^ok tr-crcany-sys/link \[tests/link.rs\] crc32c_check_value$'
check "A95g: crc32c_check_value ok in tr-crcany-sys/link" $?
# no binary other than the known b11_child one has a count mismatch after the fix
for l in ci-C87s ci-A95g; do
  m="$(run "$logs/$l.log" | grep '^MISMATCH' | grep -v 'libtransmission/libtransmission \[unittests src/lib.rs\]')"
  [ -z "$m" ]; check "$l: no MISMATCH except the known libtransmission b11_child one" $?
done
exit $rc
