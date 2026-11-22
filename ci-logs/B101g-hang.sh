#!/bin/bash
# in dev container (no ptrace, C97 reduced form): 60 serial + 30 parallel runs of the libtransmission lib test binary filtered rw10 rw13a.
cd /w/crates/libtransmission
BIN=$(ls /w/target/linux/debug/build/libtransmission/*/out/libtransmission-* | grep -v '\.d$' | head -1)
OUT=/w/ci-logs/hang-B101g.log
echo "START $(date -u +%FT%TZ) $(uptime) bin=$BIN" > $OUT
run() { # mode i
  local t0=$(date +%s)
  timeout 900 $BIN rw10 rw13a > /tmp/run.$1.$2.log 2>&1; local rc=$?
  local h=no; [ $rc = 124 ] && h=YES
  echo "$1 run=$2 rc=$rc secs=$(( $(date +%s)-t0 )) hang=$h [$(grep 'test result' /tmp/run.$1.$2.log | head -1)]" >> $OUT
  [ $rc != 0 ] && cp /tmp/run.$1.$2.log /w/ci-logs/hang-B101g-fail-$1-$2.log
  rm -f /tmp/run.$1.$2.log
}
export RUST_TEST_THREADS=1
for i in $(seq 1 60); do run serial $i; done
echo "SERIAL DONE $(date -u +%FT%TZ) $(uptime)" >> $OUT
unset RUST_TEST_THREADS
for i in $(seq 1 30); do run parallel $i; done
echo "ALL DONE $(date -u +%FT%TZ) $(uptime)" >> $OUT
