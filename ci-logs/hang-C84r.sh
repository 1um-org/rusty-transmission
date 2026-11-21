#!/bin/bash
# in container (root, SYS_PTRACE): MODE(serial|parallel) FROM TO ; appends to /w/ci-logs/hang-C84r-rw10-rw13a.log
MODE=$1; FROM=$2; TO=$3; cd /w/crates/libtransmission
BIN=$(ls /w/target/linux/debug/build/libtransmission/*/out/libtransmission-* | grep -v '\.d$' | head -1)
which gdb >/dev/null 2>&1 || { apt-get update -qq >/dev/null 2>&1; apt-get install -y -qq gdb >/dev/null 2>&1; }
OUT=/w/ci-logs/hang-C84r-rw10-rw13a.log
unset RUST_TEST_THREADS; [ "$MODE" = serial ] && export RUST_TEST_THREADS=1
for i in $(seq $FROM $TO); do
  t0=$(date +%s)
  $BIN rw10 rw13a > /tmp/run.log 2>&1 & pid=$!
  last=0; stall=0; t=0
  while kill -0 $pid 2>/dev/null && [ $t -lt 900 ]; do
    sleep 5; t=$((t+5)); sz=$(stat -c %s /tmp/run.log)
    if [ "$sz" != "$last" ]; then last=$sz; stall=0; else stall=$((stall+5)); fi
    [ $stall -ge 300 ] && break
  done
  if kill -0 $pid 2>/dev/null; then
    L=/w/ci-logs/hang-C84r-$MODE-$i
    gdb -p $pid -batch -ex 'thread apply all bt 30' > $L-gdb.log 2>&1
    cp /tmp/run.log $L-hungrun.log
    echo "$MODE run=$i HANG t=$t stall=$stall" >> $OUT
    kill -9 $pid; wait $pid 2>/dev/null; continue
  fi
  wait $pid; rc=$?
  echo "$MODE run=$i rc=$rc secs=$(( $(date +%s)-t0 )) hang=no [$(grep 'test result' /tmp/run.log | head -1)]" >> $OUT
  [ $rc -ne 0 ] && cp /tmp/run.log /w/ci-logs/hang-C84r-$MODE-$i-fail.log
done
echo "CHUNK DONE $MODE $FROM-$TO" >> $OUT
