#!/bin/sh
# HK-37 self-test: the failing-class branch of scripts/miri.sh run_one appends the WHOLE per-test output to the log, so an assertion
# line that sits after line 80 is visible (head -80 hid it). Runs the real `case "$cls"` line of miri.sh on a fixture; no cargo needed.
# Optional $1: path of the miri.sh to test (default: the one next to this directory). Exit non-zero on failure.
d=$(cd "$(dirname "$0")" && pwd)
script=${1:-$d/../miri.sh}
tmp=${TMPDIR:-/tmp}/miri-st.$$
mkdir -p "$tmp" || exit 1
f=$tmp/tests__fixture__fails.txt; log=$tmp/miri-p4.log; t=tests::fixture::fails; cls="test-failed"
: >"$log"
i=1; while [ $i -le 120 ]; do echo "filler line $i"; i=$((i+1)); done >"$f"
echo "thread 'x' panicked at fixture.rs:7: assertion failed: LATE_ASSERTION_LINE_121" >>"$f"
line=$(grep -m1 'case "\$cls" in UB\*|' "$script")
[ -n "$line" ] || { echo "FAIL: failing-class case line not found in $script"; rm -r "$tmp"; exit 1; }
eval "$line"
echo "log lines: $(wc -l <"$log")"
rc=0
if grep -q 'LATE_ASSERTION_LINE_121' "$log"; then echo "PASS: assertion line after line 80 is in the log"; else echo "FAIL: assertion line after line 80 missing from the log"; rc=1; fi
rm "$f" "$log"; rmdir "$tmp"
exit $rc
