#!/bin/bash
# in container: TAG (C61m|basem) N ; ci-inner mode: RUST_TEST_THREADS=1, no filter; stall 300s => gdb; cap 1200s/run
TAG=$1; N=${2:-8}; BIN=$3; cd /w
apt-get update -qq >/dev/null 2>&1; apt-get install -y -qq gdb >/dev/null 2>&1; which gdb
export RUST_TEST_THREADS=1; cd /w/crates/libtransmission
echo "bin=$BIN"; LOG=/w/ci-logs/hang-$TAG; hangs=0
for i in $(seq 1 $N); do
  echo "=== run $i $(date +%T)"
  $BIN > /tmp/run$i.log 2>&1 & pid=$!
  t=0; last=0; stall=0
  while kill -0 $pid 2>/dev/null && [ $t -lt 3600 ]; do
    sleep 5; t=$((t+5)); sz=$(stat -c %s /tmp/run$i.log)-$(awk "{print \$14+\$15}" /proc/$pid/stat 2>/dev/null)
    if [ "$sz" != "$last" ]; then last=$sz; stall=0; else stall=$((stall+5)); fi
    [ $stall -ge 300 ] && break
  done
  if kill -0 $pid 2>/dev/null; then
    echo "HANG run $i pid $pid t=$t stall=$stall"; hangs=$((hangs+1))
    tail -5 /tmp/run$i.log > ${LOG}-lasttests.log
    gdb -p $pid -batch -ex 'thread apply all bt 30' > ${LOG}-gdb.log 2>&1
    for d in /proc/$pid/task/*; do echo "$d $(cat $d/comm) wchan=$(cat $d/wchan)"; done > ${LOG}-tasks.log 2>&1
    cp /tmp/run$i.log ${LOG}-hungrun.log
    kill -9 $pid; wait $pid 2>/dev/null; break
  fi
  wait $pid; echo "run $i rc=$? t=$t $(grep 'test result' /tmp/run$i.log | head -1)"
done
echo "DONE hangs=$hangs"
