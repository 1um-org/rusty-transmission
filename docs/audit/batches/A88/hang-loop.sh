#!/usr/bin/env bash
# usage: a88-hang.sh MODE START END   (MODE serial|parallel); runs inside the container, /w = worktree
mode=$1; s=$2; e=$3
log=/w/ci-logs/hang-A88g-rw10-rw13a.log
bin=/w/target/linux/debug/build/libtransmission/d4646ec4b706bef9/out/libtransmission-d4646ec4b706bef9
run() { # label n
  local out=/tmp/h-$1-$2.out t0=$(date +%s)
  timeout 300 "$bin" rw10 rw13a > $out 2>&1; local rc=$? t1=$(date +%s)
  local hang=no; [ $rc -eq 124 ] && hang=YES
  echo "$1 run=$2 rc=$rc secs=$((t1-t0)) hang=$hang [$(grep '^test result' $out | head -1)]" >> $log
  [ $rc -ne 0 ] && cp $out /w/ci-logs/hang-A88g-fail-$1-$2.txt
}
for n in $(seq $s $e); do
  if [ $mode = serial ]; then run serial $n
  else run parallel ${n}a & run parallel ${n}b & wait; fi
done
