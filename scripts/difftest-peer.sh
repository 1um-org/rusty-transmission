#!/usr/bin/env bash
# Phase 4 U9b: peer-wire differential fuzzing, Rust port vs upstream C++ (compact peer lists, bitfield,
# peer-id client names, MSE DH/RC4, HTTP announce and scrape responses, the real message dispatcher, the real handshake).
# Builds both drivers (C++ in the reference image, Rust in the dev image), generates the corpus under
# target/difftest-peer/, runs both drivers over it and diffs the records.
# The Rust release profile is compared with the (NDEBUG) reference; --debug also runs the Rust debug profile.
# --debug-only: only (re)run the Rust debug profile over the existing corpus and outputs, then compare.
# Usage: scripts/difftest-peer.sh [--count N] [--session-count M] [--seed S] [--no-build] [--debug] [--debug-only] [--modes a,b]
#        scripts/difftest-peer.sh --replay <input-file>... [--modes <mode>] [--no-build]
# Inputs are the files of target/difftest-peer/corpus/<mode>/ (made by gen_corpus_peer.py from --seed/--count/--session-count:
# rerunning with the same arguments regenerates them byte for byte). When the C++ reference crashes or hangs on an input (also after
# the last record of a batch, e.g. session teardown), the input is saved to target/difftest-peer-crashes/<mode>/<name> with
# <name>.txt (mode, seed, count, session-count, case, status). msgs/handshake share one session per batch of 100: their batch inputs
# up to and including the culprit are saved in order as <name>.batch/NN_<name>. After the run everything is copied to
# ci-logs/difftest-peer-crashes/<mode>/ (survives clean-up of target/) and that path is printed.
# --replay feeds one or more saved files, in order and through one session, to both drivers (mode = the first file's directory
# name, or --modes; --replay runs the builds first unless --no-build) and prints each exit status.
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
replay_files=()
modes=compact,bitfield,clientid,mse,announce,scrape,msgs,handshake
while [ $# -gt 0 ]; do
  case "$1" in
    --session-count) scount="$2"; shift 2 ;;
    --debug) debug=1; shift ;;
    --debug-only) debug=1; only_debug=1; shift ;;
    --modes) modes="$2"; shift 2 ;;
    --replay) shift
      while [ $# -gt 0 ] && [ "${1#--}" = "$1" ]; do replay_files+=("$1"); shift; done
      [ ${#replay_files[@]} -gt 0 ] || { echo "--replay needs at least one file" >&2; exit 2; }
      replay=1 ;;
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
  # replay saved inputs, in order, through one session of both drivers (release Rust); each prints its records and exit status
  rels=()
  for f in "${replay_files[@]}"; do
    rel=$(python3 -I -c 'import os,sys; print(os.path.relpath(os.path.realpath(sys.argv[1]), sys.argv[2]))' "$f" "$root")
    case "$rel" in ../*) echo "replay file must be under $root: $f" >&2; exit 2 ;; esac
    rels+=("$rel")
  done
  rdir=$(dirname "${rels[0]}")
  case "$rdir" in *.batch) rdir=$(dirname "$rdir") ;; esac   # saved batch: <mode>/<name>.batch/NN_<input>
  case "$modes" in *,*) rmode=$(basename "$rdir") ;; *) rmode=$modes ;; esac
  case "$rmode" in compact|bitfield|clientid|mse|announce|scrape|msgs|handshake) ;; *) echo "unknown replay mode '$rmode' (file not in a <mode>/ directory? use --modes <mode>)" >&2; exit 2 ;; esac
  wrels=()
  for r in "${rels[@]}"; do wrels+=("/w/$r"); done
  echo "==> replay ${rels[*]} mode=$rmode: C++ reference"
  docker run --rm -v "$root":/w "$ref" sh -c 'd=$1; m=$2; shift 2; "$d" "$m" "$@"; echo "exit status: $?"' _ "/w/$work/cpp-driver-peer" "$rmode" "${wrels[@]}" || true
  echo "==> replay ${rels[*]} mode=$rmode: Rust"
  scripts/dev.sh sh -c 'd=$1; m=$2; shift 2; "$d" "$m" "$@"; echo "exit status: $?"' _ "$tgt/release/difftest-peer" "$rmode" "${wrels[@]}" || true
  exit 0
fi

if [ "$only_debug" = 0 ]; then
echo "==> generate corpus (count=$count session-count=$scount seed=$seed)"
rm -rf "$corpus" "$out"
rm -rf target/difftest-peer-crashes   # this script's own crash dir only (old inputs of another seed/count must not look current)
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
  # save the input(s) of every C++ crash/hang: run_driver.py writes <mode>.cpp.out.crashes (kind, why, culprit, batch inputs in order)
  python3 -I - "$out" "$corpus" target/difftest-peer-crashes ci-logs/difftest-peer-crashes "$seed" "$count" "$scount" "$modes" <<'PYEOF' || echo "C++ CRASH SAVE FAILED: save step aborted (the gate continues)"
import os, shutil, sys
out, corpus, cdir, durable, seed, count, scount, modes = sys.argv[1:9]
n = 0
failed = 0
for mode in modes.split(','):
    f = os.path.join(out, mode + '.cpp.out.crashes')
    if not os.path.exists(f):
        continue
    for ln in open(f).read().split('\n'):
        if not ln:
            continue
        try:
            kind, why, culprit, batch = ln.split('\t')
            batch = batch.split(',')
            d = os.path.join(cdir, mode)
            os.makedirs(d, exist_ok=True)
            dst = os.path.join(d, culprit)
            shutil.copyfile(os.path.join(corpus, mode, culprit), dst)
            saved = [dst]
            if mode in ('msgs', 'handshake') and len(batch) > 1:
                bd = dst + '.batch'
                shutil.rmtree(bd, ignore_errors=True)   # no stale NN_ files of an older, longer batch
                os.makedirs(bd, exist_ok=True)
                saved = []
                for k, b in enumerate(batch):
                    p = os.path.join(bd, '%02d_%s' % (k, b))
                    shutil.copyfile(os.path.join(corpus, mode, b), p)
                    saved.append(p)
            ddst = os.path.join(durable, mode)
            shutil.rmtree(os.path.join(ddst, culprit + '.batch'), ignore_errors=True)
            replay = ' '.join(os.path.join(ddst, os.path.relpath(p, d)) for p in saved)
            open(dst + '.txt', 'w').write('mode=%s\ncase=%s\nseed=%s\ncount=%s\nsession_count=%s\nkind=%s\ncpp_status=%s\nbatch_inputs=%s\nnote=the culprit is the record that had a header but no END (the driver flushes after both), or, kind=teardown, the whole batch (the process died or hung after the last record); msgs/handshake share one session per batch, so replay the saved batch in order\ncorpus=%s/%s/%s\nreplay: scripts/difftest-peer.sh --replay %s\n' % (mode, culprit, seed, count, scount, kind, why, ','.join(batch), corpus, mode, culprit, replay))
            os.makedirs(ddst, exist_ok=True)
            for p in saved + [dst + '.txt']:
                t = os.path.join(ddst, os.path.relpath(p, d))
                os.makedirs(os.path.dirname(t), exist_ok=True)
                shutil.copyfile(p, t)
            print('C++ CRASH SAVED: %s (%s %s, seed %s, %d input(s)); durable copy: %s; replay: scripts/difftest-peer.sh --replay %s' % (dst, kind, why, seed, len(saved), ddst, replay))
            n += 1
        except Exception as e:
            failed += 1
            print('C++ CRASH SAVE FAILED: %s %s: %s (the gate continues)' % (mode, ln, e))
print('C++ crashes saved: %d (save failures: %d); durable copies: %s' % (n, failed, durable))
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

# teardown/between crashes and hangs (not records, so not in the table above): one `TEARDOWN|BETWEEN <impl> <mode> N` line
# per non-zero count appended to the p4 log (nothing when all are zero). A Rust one FAILS the gate (exit 1); a C++ one is
# flagged only, like cpp_crash (the table row, no exit code change).
tdrc=0
python3 -I - "$out" ci-logs/difftest-peer-p4.log "$modes" <<'PYEOF' || tdrc=$?
import os, sys
out, log, modes = sys.argv[1:4]
lines = []
rust = []
cpp = []
for mode in modes.split(','):
    for impl, suf in (('cpp', 'cpp'), ('rust', 'rs'), ('rust-debug', 'rsdbg')):
        f = os.path.join(out, '%s.%s.out.crashes' % (mode, suf))
        if not os.path.exists(f):
            continue
        cnt = {'teardown': 0, 'between': 0}
        for ln in open(f).read().split('\n'):
            k = ln.split('\t')[0]
            if k in cnt:
                cnt[k] += 1
        for k, word in (('teardown', 'TEARDOWN'), ('between', 'BETWEEN')):
            if cnt[k]:
                lines.append('%s %s %s %d' % (word, impl, mode, cnt[k]))
                (cpp if impl == 'cpp' else rust).append('%s %s %s' % (impl, mode, k))
if lines:
    with open(log, 'a') as fh:
        fh.write('\n'.join(lines) + '\n')
    print('\n'.join(lines))
if cpp:
    print('GATE FLAG: C++ teardown/between crash or hang (%s); inputs saved, see above' % ', '.join(cpp))
if rust:
    print('GATE FAIL: Rust teardown/between crash or hang (%s)' % ', '.join(rust))
    sys.exit(1)
PYEOF
exit $tdrc
