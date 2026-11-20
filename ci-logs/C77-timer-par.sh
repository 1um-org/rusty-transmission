#!/bin/bash
BIN=/w/target/linux/debug/build/libtransmission/81e960a187cf8452/out/libtransmission-81e960a187cf8452
cd /w/crates/libtransmission; mkdir -p /w/ci-logs/C77-timer-fail
for w in 1 2 3 4; do
 ( for i in $(seq 1 25); do
    $BIN TimerTest_ > /tmp/w${w}r${i}.log 2>&1; rc=$?
    echo "w$w run $i rc=$rc"
    [ $rc -ne 0 ] && cp /tmp/w${w}r${i}.log /w/ci-logs/C77-timer-fail/w${w}r${i}.log
   done ) &
done
wait
