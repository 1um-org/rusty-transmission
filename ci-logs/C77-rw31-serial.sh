#!/bin/bash
BIN=/w/target/linux/debug/build/libtransmission/81e960a187cf8452/out/libtransmission-81e960a187cf8452
cd /w/crates/libtransmission
f=0
for i in $(seq 1 20); do $BIN TimerTest_RW31_timerArmedInCallbackUsesCurrentTime >/tmp/ser.log 2>&1 || f=$((f+1)); done
grep -h "test result\|running" /tmp/ser.log
echo "serial runs=20 fail=$f"
