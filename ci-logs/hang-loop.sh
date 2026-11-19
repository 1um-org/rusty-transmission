#!/bin/bash
# runs in container: N loops of the lib test binary, watchdog 900s, stack dump on hang
cd /w
BIN=/w/target/linux/debug/build/libtransmission/77a6fafff227c9fb/out/libtransmission-77a6fafff227c9fb; export RUST_TEST_THREADS=1; cd /w/crates/libtransmission
echo "bin=$BIN"
for i in $(seq 1 ${N:-10}); do
  echo "=== run $i $(date +%T)"
  $BIN > /tmp/run$i.log 2>&1 &
  pid=$!
  t=0
  while kill -0 $pid 2>/dev/null && [ $t -lt 900 ]; do sleep 5; t=$((t+5)); done
  if kill -0 $pid 2>/dev/null; then
    echo "HANG run $i pid $pid"
    { for d in /proc/$pid/task/*; do echo "--- $d $(cat $d/comm) wchan=$(cat $d/wchan) syscall=$(cat $d/syscall)"; cat $d/stack 2>&1|head -20; done; grep ctxt /proc/$pid/status; tail -3 /tmp/run$i.log; } > /w/ci-logs/hang-C61-stacks.log 2>&1
    cp /tmp/run$i.log /w/ci-logs/hang-C61-hungrun.log
    kill -9 $pid; echo HANG; exit 3
  fi
  wait $pid; echo "run $i rc=$? $(grep 'test result' /tmp/run$i.log | head -1)"
done
echo ALLCLEAN
