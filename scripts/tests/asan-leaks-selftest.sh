#!/bin/sh
# HK-19 self-test: asan-leaks.py must class the fixture's three leaks harness / harness-test / rust-project.
d=$(cd "$(dirname "$0")" && pwd)
out=$(python3 -I "$d/../asan-leaks.py" "$d/asan-leaks-fixture.txt") || exit 1
echo "$out"
echo "$out" | grep -q '^== harness: 1 distinct' || { echo "FAIL harness"; exit 1; }
echo "$out" | grep -q '^== harness-test: 1 distinct' || { echo "FAIL harness-test"; exit 1; }
echo "$out" | grep -q '^== rust-project: 1 distinct' || { echo "FAIL rust-project"; exit 1; }
echo "$out" | grep -q 'test: libtransmission::tests::foo_test::leaky_body' || { echo "FAIL test name"; exit 1; }
echo "asan-leaks selftest ok"
