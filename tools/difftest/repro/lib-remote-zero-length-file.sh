#!/bin/sh
# U9a class A repro (fmt NaN): `transmission-remote -t 1 -f` on a torrent whose first file has length 0 prints
# "nan%" (C++, fmt) or "NaN%" (Rust). Run with each binary and diff the output.
# Usage: lib-remote-zero-length-file.sh <path-to-transmission-remote>   (from the repo root)
python3 -I tools/difftest/remote_stub.py 19291 edge /tmp/u9a-nan.log &
srv=$!
sleep 1
"$1" 127.0.0.1:19291 -t 1 -f
kill $srv
