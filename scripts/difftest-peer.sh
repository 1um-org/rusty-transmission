#!/usr/bin/env bash
# Phase 4 U9b: peer-wire differential fuzzing, Rust port vs upstream C++ (compact peer lists, bitfield,
# peer-id client names, MSE DH/RC4, HTTP announce and scrape responses, the real message dispatcher, the real handshake).
# Builds both drivers (C++ in the reference image, Rust in the dev image), generates the corpus under
# target/difftest-peer/, runs both drivers over it and diffs the records.
# The Rust release profile is compared with the (NDEBUG) reference; --debug also runs the Rust debug profile.
# --debug-only: only (re)run the Rust debug profile over the existing corpus and outputs, then compare.
# Usage: scripts/difftest-peer.sh [--count N] [--session-count M] [--seed S] [--no-build] [--debug] [--debug-only] [--modes a,b]
# Output: ci-logs/difftest-peer-p4.log (summary + first examples of each difference class)
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

count=3000
scount=1500
seed=20261115
build=1
debug=0
only_debug=0
modes=compact,bitfield,clientid,mse,announce,scrape,msgs,handshake
while [ $# -gt 0 ]; do
  case "$1" in
    --count) count="$2"; shift 2 ;;
    --session-count) scount="$2"; shift 2 ;;
    --seed) seed="$2"; shift 2 ;;
    --no-build) build=0; shift ;;
    --debug) debug=1; shift ;;
    --debug-only) debug=1; only_debug=1; shift ;;
    --modes) modes="$2"; shift 2 ;;
    *) echo "unknown arg $1" >&2; exit 2 ;;
  esac
done

ref=rusty-transmission/reference:4.1.4
work=target/difftest-peer
corpus=$work/corpus
out=$work/out
tgt=/w/target/linux-u9b
mkdir -p "$work" ci-logs

if [ "$build" = 1 ]; then
  echo "==> build C++ driver (reference image)"
  docker run --rm -v "$root":/w "$ref" sh /w/tools/difftest/cpp/build_peer.sh
  echo "==> build Rust driver (dev image)"
  scripts/dev.sh env CARGO_TARGET_DIR=$tgt cargo build --release -p difftest --bin difftest-peer
  [ "$debug" = 1 ] && scripts/dev.sh env CARGO_TARGET_DIR=$tgt cargo build -p difftest --bin difftest-peer
fi

if [ "$only_debug" = 0 ]; then
echo "==> generate corpus (count=$count session-count=$scount seed=$seed)"
rm -rf "$corpus" "$out"
mkdir -p "$out"
python3 -I tools/difftest/gen_corpus_peer.py --out "$corpus" --count "$count" --session-count "$scount" --seed "$seed"
fi

# session-backed modes run in small batches (one session per process; crash isolation by run_driver.py)
bs='case $1 in msgs|handshake) echo 100 ;; *) echo 500 ;; esac'

if [ "$only_debug" = 0 ]; then
echo "==> run C++ driver"
docker run --rm --name u9b-cpp -v "$root":/w "$ref" sh -c "
  bs() { $bs; }
  for m in $(echo "$modes" | tr , ' '); do
    python3 -I /w/tools/difftest/run_driver.py --batch \$(bs \$m) /w/$work/cpp-driver-peer \$m /w/$corpus/\$m /w/$out/\$m.cpp.out
  done"
fi

echo "==> run Rust driver (release$([ "$debug" = 1 ] && echo ', then debug'))"
scripts/dev.sh sh -c "
  bs() { $bs; }
  for m in $(echo "$modes" | tr , ' '); do
    if [ $only_debug = 0 ]; then python3 -I /w/tools/difftest/run_driver.py --batch \$(bs \$m) $tgt/release/difftest-peer \$m /w/$corpus/\$m /w/$out/\$m.rs.out; fi
    if [ $debug = 1 ]; then python3 -I /w/tools/difftest/run_driver.py --batch \$(bs \$m) $tgt/debug/difftest-peer \$m /w/$corpus/\$m /w/$out/\$m.rsdbg.out; fi
  done"

echo "==> compare"
python3 -I tools/difftest/compare_peer.py "$corpus" "$out" ci-logs/difftest-peer-p4.log
echo "log: ci-logs/difftest-peer-p4.log"
