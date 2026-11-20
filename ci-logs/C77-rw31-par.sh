#!/bin/bash
BIN=$(ls -t /w/target/linux/debug/build/libtransmission/*/out/libtransmission-* | grep -v '\.d$' | head -1)
cd /w/crates/libtransmission
for w in 1 2 3 4; do
 ( for i in $(seq 1 25); do
    $BIN TimerTest_RW31 > /tmp/r2w${w}r${i}.log 2>&1; rc=$?
    echo "w$w run $i rc=$rc"
    [ $rc -ne 0 ] && grep -h "^test .*FAILED\|failed" /tmp/r2w${w}r${i}.log | head -3 | sed "s/^/w$w r$i: /"
   done ) &
done
wait
