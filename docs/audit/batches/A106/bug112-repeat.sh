#!/bin/sh
# BUG-112: 20 runs of tests::bug112_regress, run inside the swa container from the repo root (never on the host).
# The test binary is built once, then run 20 times; prints the pass count and exits 0 only when 20 of 20 pass.
set -u
bin=$(cargo test -p libtransmission --lib --no-run --message-format=json 2>/dev/null | sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' | tail -n 1)
[ -n "$bin" ] || { echo "no test binary"; exit 2; }
pass=0
i=1
while [ "$i" -le 20 ]; do
    if "$bin" tests::bug112_regress --test-threads=1 > "target/bug112-repeat-$i.log" 2>&1; then
        pass=$((pass + 1))
    else
        echo "run $i FAILED (target/bug112-repeat-$i.log)"
    fi
    i=$((i + 1))
done
echo "bug112_regress: $pass of 20 passed"
[ "$pass" -eq 20 ]
