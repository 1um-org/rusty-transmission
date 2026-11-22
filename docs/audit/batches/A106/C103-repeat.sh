#!/bin/sh
# BUG-103: 20 repeats of the three bug103 tests, inside the dev container (run from the repo root with
# scripts/dev.sh sh docs/audit/batches/A106/C103-repeat.sh). Prints one line per run and the pass count.
cd /w || exit 2
cargo test -p libtransmission --lib --no-run >/dev/null 2>&1 || { echo "build failed"; exit 2; }
pass=0; i=0
while [ "$i" -lt 20 ]; do
  i=$((i + 1))
  if cargo test -p libtransmission --lib -- bug103 >/tmp/c103-run.out 2>&1; then
    pass=$((pass + 1)); echo "run $i ok: $(grep 'test result' /tmp/c103-run.out)"
  else
    echo "run $i FAILED"; cat /tmp/c103-run.out
  fi
done
echo "repeat: $pass/20 passed"
[ "$pass" -eq 20 ]
