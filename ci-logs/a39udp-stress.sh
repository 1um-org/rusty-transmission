#!/bin/sh
# usage: a39udp-stress.sh N  -- N rounds: announce group x3 concurrently, each with the full lib suite running alongside
BIN=$(ls /w/target/linux/debug/build/libtransmission/*/out/libtransmission-* | grep -v '\.d$' | head -1)
cd /w
f=0
for i in $(seq 1 $1); do
  $BIN --skip announce > /tmp/full.$i.out 2>&1 &
  P=$!
  for k in 1 2 3; do $BIN announce > /tmp/s.$i.$k.out 2>&1 || { f=$((f+1)); echo "round $i/$k FAIL"; grep -E "panicked|FAILED|failed" /tmp/s.$i.$k.out | head -8; } & done
  wait
done
echo "stress failures $f"
