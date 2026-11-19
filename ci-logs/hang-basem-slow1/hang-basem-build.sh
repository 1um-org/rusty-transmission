#!/bin/bash
cd /w
cargo test -p libtransmission --lib --no-run 2>&1 | tail -5
BIN=$(ls -t /w/target/linux/debug/build/libtransmission/*/out/libtransmission-* 2>/dev/null | grep -v '\.d$' | head -1)
exec bash /w/ci-logs/hang-C61m.sh basem 8 "$BIN"
