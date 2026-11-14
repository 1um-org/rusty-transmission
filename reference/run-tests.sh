#!/usr/bin/env bash
# Reproduce the reference test run from the image. Run from anywhere.
# Usage: reference/run-tests.sh [run-name ...]   (default: run1 run2)
# Output: reference/xml/<run>/<binary>.xml and reference/logs/<run>-ctest.log
set -u
cd "$(dirname "$0")/.."
IMG=${IMG:-rusty-transmission/reference:4.1.4}
RUNS=("$@"); [ ${#RUNS[@]} -eq 0 ] && RUNS=(run1 run2)
for run in "${RUNS[@]}"; do
  mkdir -p "reference/xml/$run" reference/logs
  docker run --rm -v "$PWD/reference:/out" "$IMG" bash -c '
    run='"$run"'
    mkdir -p /out/xml/$run
    cd /opt/transmission-build
    # 1) every gtest binary, one XML each (run from its own dir, as ctest does)
    for b in tests/libtransmission/libtransmission-test tests/libtransmission-app/libtransmission-app-test; do
      n=$(basename $b); (cd $(dirname $b) && ./$n --gtest_output=xml:/out/xml/$run/$n.xml) > /out/logs/$run-$n.log 2>&1
    done
    # 2) full ctest (gtest cases individually + transmission-show script tests)
    ctest --output-on-failure -j1 --timeout 300 > /out/logs/$run-ctest.log 2>&1
    true'
done
