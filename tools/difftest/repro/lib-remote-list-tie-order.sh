#!/bin/sh
# U9a class A-low repro: `transmission-remote -l` row order for torrents with equal addedDate (more than 16 torrents).
# Needs python3 and a transmission-remote; run once with the C++ binary and once with the Rust binary and diff the output.
# Usage: lib-remote-list-tie-order.sh <path-to-transmission-remote>   (from the repo root)
python3 -I tools/difftest/remote_stub.py 19290 edge /tmp/u9a-tie.log &
srv=$!
sleep 1
"$1" 127.0.0.1:19290 -l
kill $srv
