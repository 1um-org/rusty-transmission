#!/bin/sh
# HK-19 / HK-19r self-test: asan-leaks.py must give every fixture leak the expected class. Exit non-zero on any mismatch.
# Optional $1: path of the classifier script (default: the one next to this directory), to run an older version on the fixture.
d=$(cd "$(dirname "$0")" && pwd)
script=${1:-$d/../asan-leaks.py}
out=$(python3 -I "$script" "$d/asan-leaks-fixture.txt") || exit 1
echo "$out"
# expected: <class><TAB><bytes of the leak>; the fixture's byte count identifies the case (shown in the site line)
exp="harness	96
harness-test	4096
rust-project	128
rust-project	201
rust-project	202
rust-project	203
rust-project	204
rust-project	205
rust-project	206
harness-test	207
harness-test	208
harness-test	209
harness-test	210
other	211"
got=$(echo "$out" | awk '/^== /{c=$2; sub(/:$/,"",c); next} /^ *[0-9][0-9]* obj/{printf "%s\t%d\n", c, $3}' | sort)
want=$(echo "$exp" | sort)
if [ "$got" != "$want" ]; then
  echo "FAIL class mismatch; expected (class, bytes):"; echo "$want"; echo "got:"; echo "$got"; exit 1
fi
echo "$out" | grep -q 'test: libtransmission::tests::foo_test::leaky_body' || { echo "FAIL test name"; exit 1; }
echo "asan-leaks selftest ok"
