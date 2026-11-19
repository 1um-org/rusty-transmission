#!/bin/bash
# in container: TAG (r|base), N runs, find test binary, watchdog 900s, gdb dump on hang
TAG=$1; N=$2; cd /w
apt-get update -qq >/dev/null 2>&1; apt-get install -y -qq gdb >/dev/null 2>&1; which gdb
BIN=$(ls -t /w/target/linux/debug/build/libtransmission/*/out/libtransmission-* 2>/dev/null | grep -v '\.d$' | head -1)
echo "bin=$BIN"; cd /w/crates/libtransmission
LOG=/w/ci-logs/hang-$TAG
$BIN --list 2>/dev/null | grep ': test$' | sed 's/: test$//' | sort > /tmp/all.txt
hangs=0
for i in $(seq 1 ${N:-8}); do
  echo "=== run $i $(date +%T)"
  $BIN --format pretty > /tmp/run$i.log 2>&1 &
  pid=$!; t=0
  while kill -0 $pid 2>/dev/null && [ $t -lt 900 ]; do sleep 5; t=$((t+5)); done
  if kill -0 $pid 2>/dev/null; then
    echo "HANG run $i pid $pid"; hangs=$((hangs+1))
    gdb -p $pid -batch -ex 'thread apply all bt 25' > ${LOG}-gdb.log 2>&1
    for d in /proc/$pid/task/*; do echo "$d $(cat $d/comm) wchan=$(cat $d/wchan)"; done > ${LOG}-tasks.log 2>&1
    grep -E '^test .* \.\.\. ' /tmp/run$i.log | sed -E 's/^test (.*) \.\.\. .*/\1/' | sort > /tmp/done.txt
    comm -23 /tmp/all.txt /tmp/done.txt > ${LOG}-unfinished.log
    cp /tmp/run$i.log ${LOG}-hungrun.log
    kill -9 $pid; wait $pid 2>/dev/null
    echo "unfinished: $(wc -l < ${LOG}-unfinished.log)"; break
  fi
  grep -E "^test .* FAILED$" /tmp/run$i.log | sed "s/^/run $i: /" >> ${LOG}-fails.log
  wait $pid; echo "run $i rc=$? $(grep 'test result' /tmp/run$i.log | head -1)"
done
echo "DONE hangs=$hangs"
