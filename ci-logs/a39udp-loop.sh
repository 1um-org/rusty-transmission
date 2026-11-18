#!/bin/sh
# usage: a39udp-loop.sh N filter   (inside the dev container, after cargo test --no-run)
BIN=$(ls /w/target/linux/debug/build/libtransmission/*/out/libtransmission-* | grep -v '\.d$' | head -1)
echo bin=$BIN
cd /w
f=0
for i in $(seq 1 $1); do
  $BIN $2 > /tmp/run.$i.out 2>&1 || { f=$((f+1)); echo "run $i FAIL"; grep -v "^\[20" /tmp/run.$i.out | grep -A25 "^failures:" | head -50; }
done
echo "failures $f / $1"; tail -3 /tmp/run.1.out
