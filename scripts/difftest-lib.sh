#!/usr/bin/env bash
# Phase 4 U9a: differential tests for the replaced-library rows (fmt, fast_float, utfcpp, wide-integer, small,
# sigslot/observable) and the three Phase 3 behaviour fixes (tr_dht.020, remote.361, session.455),
# Rust port vs the upstream C++ reference. Also whole-program runs of transmission-show/-create/-edit.
# Usage: scripts/difftest-lib.sh [--count N] [--seed S] [--no-build]
# Output: ci-logs/difftest-lib-p4.log; work files under target/difftest-lib/ (not committed).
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
dev=rusty-transmission/dev:latest
work=target/difftest-lib
rs=/w/target/linux-u9a
modes="pct ratio values clients addr num range utf8 dh observable mime transports fpm dht"
mkdir -p "$work/out" ci-logs

if [ "$build" = 1 ]; then
  echo "==> build C++ driver (reference image)"
  docker run --rm --name u9a-cppbuild -v "$root":/w "$ref" sh /w/tools/difftest/cpp/build_lib.sh
  echo "==> build Rust drivers and utils (dev image, release and debug)"
  scripts/dev.sh env CARGO_TARGET_DIR=$rs cargo build --release -p difftest -p utils
  scripts/dev.sh env CARGO_TARGET_DIR=$rs cargo build -p difftest
fi

echo "==> generate cases and payload (count=$count seed=$seed)"
rm -rf "$work/cases" "$work/out" "$work/payload" "$work/prog-ref" "$work/prog-rs"
mkdir -p "$work/out"
python3 -I tools/difftest/gen_lib_cases.py --out "$work/cases" --count "$count" --seed "$seed"
python3 -I tools/difftest/gen_lib_payload.py "$work/payload"

echo "==> run C++ driver (reference image, no network)"
docker run --rm --network none --name u9a-cpp -v "$root":/w "$ref" sh -c "
  for m in $modes; do
    timeout 500 /w/$work/cpp-driver-lib \$m /w/$work/cases/\$m.cases > /w/$work/out/\$m.cpp.out 2> /w/$work/out/\$m.cpp.err || echo \"C++ \$m exit \$?\"
  done
  /w/$work/cpp-consts-session > /w/$work/out/consts.cpp.out"

echo "==> run Rust driver (dev image, no network): release, then debug"
docker run --rm --network none --name u9a-rs -v "$root":/w "$dev" sh -c "
  for m in $modes; do
    timeout 500 $rs/release/difftest-lib \$m /w/$work/cases/\$m.cases > /w/$work/out/\$m.rs.out 2> /w/$work/out/\$m.rs.err || echo \"Rust \$m exit \$?\"
    timeout 500 $rs/debug/difftest-lib \$m /w/$work/cases/\$m.cases > /w/$work/out/\$m.rsdbg.out 2> /w/$work/out/\$m.rsdbg.err || echo \"Rust debug \$m exit \$?\"
  done
  $rs/release/difftest-lib consts > /w/$work/out/consts.rs.out"

echo "==> whole programs: transmission-show/-create/-edit/-remote and the CURLAUTH_ANY server test"
docker run --rm --network none --name u9a-prog-ref -v "$root":/w "$ref" sh -c "
  sh /w/tools/difftest/lib-programs.sh /usr/local/bin /w/$work/prog-ref && sh /w/tools/difftest/lib-curlauth.sh /usr/local/bin /w/$work/prog-ref && sh /w/tools/difftest/lib-remote.sh /usr/local/bin /w/$work/prog-ref"
docker run --rm --network none --name u9a-prog-rs -v "$root":/w "$dev" sh -c "
  sh /w/tools/difftest/lib-programs.sh $rs/release /w/$work/prog-rs && sh /w/tools/difftest/lib-curlauth.sh $rs/release /w/$work/prog-rs && sh /w/tools/difftest/lib-remote.sh $rs/release /w/$work/prog-rs"

echo "==> compare"
python3 -I tools/difftest/compare_lib.py "$work" ci-logs/difftest-lib-p4.log
echo "log: ci-logs/difftest-lib-p4.log"
