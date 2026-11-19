#!/usr/bin/env bash
# Phase 4 U9b: peer-wire differential fuzzing, Rust port vs upstream C++ (compact peer lists, bitfield,
# peer-id client names, MSE DH/RC4, HTTP announce and scrape responses, the real message dispatcher, the real handshake).
# Builds both drivers (C++ in the reference image, Rust in the dev image), generates the corpus under
# target/difftest-peer/, runs both drivers over it and diffs the records.
# The Rust release profile is compared with the (NDEBUG) reference; --debug also runs the Rust debug profile.
# --debug-only: only (re)run the Rust debug profile over the existing corpus and outputs, then compare.
# Usage: scripts/difftest-peer.sh [--count N] [--session-count M] [--seed S] [--no-build] [--debug] [--debug-only] [--modes a,b]
#        scripts/difftest-peer.sh --replay <input-file> [--modes <mode>] [--no-build]
# Inputs are the files of target/difftest-peer/corpus/<mode>/ (made by gen_corpus_peer.py from --seed/--count: rerunning with
# the same arguments regenerates them byte for byte). When the C++ reference crashes or hangs on an input, the input is saved to
# target/difftest-peer-crashes/<mode>/<name> with <name>.txt (mode, seed, case, status as run_driver.py recorded it) and its path
# is printed. --replay feeds one such file to both drivers (mode = the file's directory name, or --modes) and prints each exit status.
# Output: ci-logs/difftest-peer-p4.log (summary + first examples of each difference class)
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

count=3000
scount=1500
seed=20261115
build=1
debug=0
only_debug=0
replay=
modes=compact,bitfield,clientid,mse,announce,scrape,msgs,handshake
while [ $# -gt 0 ]; do
  case "$1" in
    --session-count) scount="$2"; shift 2 ;;
    --debug) debug=1; shift ;;
    --debug-only) debug=1; only_debug=1; shift ;;
    --modes) modes="$2"; shift 2 ;;
    --replay) replay="$2"; shift 2 ;;
    *) difftest_opt "$@"; [ "$DT_SHIFT" -gt 0 ] || { echo "unknown arg $1" >&2; exit 2; }; shift "$DT_SHIFT" ;;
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

if [ -n "$replay" ]; then
  # replay one saved input through both drivers (release Rust); each prints its records and exit status
  rel=$(python3 -I -c 'import os,sys; print(os.path.relpath(os.path.realpath(sys.argv[1]), sys.argv[2]))' "$replay" "$root")
  case "$rel" in ../*) echo "replay file must be under $root" >&2; exit 2 ;; esac
  case "$modes" in *,*) rmode=$(basename "$(dirname "$rel")") ;; *) rmode=$modes ;; esac
  echo "==> replay $rel mode=$rmode: C++ reference"
  docker run --rm -v "$root":/w "$ref" sh -c "/w/$work/cpp-driver-peer $rmode /w/$rel; echo \"exit status: \$?\"" || true
  echo "==> replay $rel mode=$rmode: Rust"
  scripts/dev.sh sh -c "$tgt/release/difftest-peer $rmode /w/$rel; echo \"exit status: \$?\"" || true
  exit 0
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

if [ "$only_debug" = 0 ]; then
  # save the input of every C++ crash/hang (run_driver.py records them as "STATUS CRASH <why>")
  python3 -I - "$out" "$corpus" target/difftest-peer-crashes "$seed" "$modes" <<'PYEOF'
import os, shutil, sys
out, corpus, cdir, seed, modes = sys.argv[1:6]
n = 0
for mode in modes.split(','):
    f = os.path.join(out, mode + '.cpp.out')
    if not os.path.exists(f):
        continue
    name = None
    lines = open(f, 'rb').read().split(b'\n')
    for i, ln in enumerate(lines):
        if ln.startswith(b'== '):
            name = os.path.basename(ln[3:].decode())
        elif ln.startswith(b'STATUS CRASH') and name:
            why = ln[7:].decode()
            d = os.path.join(cdir, mode)
            os.makedirs(d, exist_ok=True)
            dst = os.path.join(d, name)
            shutil.copyfile(os.path.join(corpus, mode, name), dst)
            open(dst + '.txt', 'w').write('mode=%s\ncase=%s\nseed=%s\ncpp_status=%s\nnote=run_driver.py blames every record lost with a crashed batch (buffered stdout): an earlier input of the batch may be innocent, replay tells\ncorpus=%s/%s/%s\nreplay: scripts/difftest-peer.sh --replay %s\n' % (mode, name, seed, why, corpus, mode, name, dst))
            print('C++ CRASH SAVED: %s (%s, seed %s); replay: scripts/difftest-peer.sh --replay %s' % (dst, why, seed, dst))
            n += 1
print('C++ crashes saved: %d' % n)
PYEOF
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
