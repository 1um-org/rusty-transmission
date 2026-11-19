#!/usr/bin/env bash
# Phase 4 U1: parser differential test, Rust port vs upstream C++ (benc, JSON, metainfo, magnet).
# Builds both drivers (C++ in the reference image, Rust in the dev image), generates the corpus
# under target/difftest/, runs both drivers over it and diffs the records.
# The Rust release profile is the one compared with C++ (the reference build is RelWithDebInfo with
# -DNDEBUG, so TR_ASSERT is off there; Rust release has debug_assertions off). The Rust debug profile
# (TR_ASSERT on, overflow checks on) is also run and its deviations from the release outputs are listed.
# Usage: scripts/difftest-parsers.sh [--count N] [--seed S] [--no-build]
# Output: ci-logs/difftest-parsers-p4.log (summary + first examples of each difference class)
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

count=3000
seed=20261115
build=1
while [ $# -gt 0 ]; do
  case "$1" in
    --count) count="$2"; shift 2 ;;
    --seed) seed="$2"; shift 2 ;;
    --no-build) build=0; shift ;;
    *) echo "unknown arg $1" >&2; exit 2 ;;
  esac
done

ref=rusty-transmission/reference:4.1.4
work=target/difftest
corpus=$work/corpus
out=$work/out
mkdir -p "$work" "$out" ci-logs
# batch size per mode, defined once for both container shells below
bs='bs() { case $1 in metainfo|magnet) echo 1 ;; *) echo 500 ;; esac; }'

if [ "$build" = 1 ]; then
  echo "==> build C++ driver (reference image)"
  docker run --rm -v "$root":/w "$ref" sh /w/tools/difftest/cpp/build.sh
  docker run --rm -e NOFMA=1 -v "$root":/w "$ref" sh /w/tools/difftest/cpp/build.sh
  echo "==> build Rust driver (dev image, release and debug)"
  scripts/dev.sh cargo build --release -p difftest
  scripts/dev.sh cargo build -p difftest
fi

echo "==> generate corpus (count=$count seed=$seed)"
rm -rf "$corpus" "$out"
mkdir -p "$out"
python3 -I tools/difftest/gen_corpus.py --out "$corpus" --count "$count" --seed "$seed"

echo "==> run C++ drivers (stock, then -ffp-contract=off variant)"
# metainfo and magnet run one process per input: the order of trackers inside a tier follows
# tr_interned_string quark values, i.e. the interning history of the process (upstream behaviour).
docker run --rm -v "$root":/w "$ref" sh -c "$bs"'
  for m in benc json metainfo magnet; do
    python3 -I /w/tools/difftest/run_driver.py --batch $(bs $m) /w/target/difftest/cpp-driver $m /w/target/difftest/corpus/$m /w/target/difftest/out/$m.cpp.out
    python3 -I /w/tools/difftest/run_driver.py --batch $(bs $m) /w/target/difftest/cpp-driver-nofma $m /w/target/difftest/corpus/$m /w/target/difftest/out/$m.cppnofma.out
  done'

echo "==> run Rust driver (release, then debug)"
scripts/dev.sh sh -c "$bs"'
  for m in benc json metainfo magnet; do
    python3 -I /w/tools/difftest/run_driver.py --batch $(bs $m) /w/target/linux/release/difftest $m /w/target/difftest/corpus/$m /w/target/difftest/out/$m.rs.out
    python3 -I /w/tools/difftest/run_driver.py --batch $(bs $m) /w/target/linux/debug/difftest $m /w/target/difftest/corpus/$m /w/target/difftest/out/$m.rsdbg.out
  done'

echo "==> compare"
python3 -I tools/difftest/compare.py "$corpus" "$out" ci-logs/difftest-parsers-p4.log
echo "log: ci-logs/difftest-parsers-p4.log"
