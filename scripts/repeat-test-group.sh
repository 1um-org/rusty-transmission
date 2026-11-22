#!/bin/sh
# B103: run the libtransmission ASan test binary with a filter N times, keep every failing run's output.
# Run INSIDE the dev container (same image/mounts as scripts/dev.sh), after `scripts/asan.sh build`.
# Usage: scripts/repeat-test-group.sh FILTER N THREADS|default OUTDIR LABEL
#   results: OUTDIR/LABEL/summary.txt (one line per batch), OUTDIR/LABEL/fail-NNN.txt (full output of failing runs)
# Host command (one foreground docker run per batch, from the worktree root):
#   docker run --rm --user "$(id -u):$(id -g)" -v "$PWD":/w -w /w -e HOME=/tmp -e CARGO_HOME=/cargo \
#     -v rusty-transmission-cargo-registry:/cargo rusty-transmission/dev:latest \
#     sh /w/scripts/repeat-test-group.sh tests::rw31d_access 50 default ci-logs/repeat-B103 par-A
set -u
filter="$1"; n="$2"; thr="$3"; outdir="$4"; label="$5"
d="$outdir/$label"; mkdir -p "$d"
T=/w/target/linux-asan
export ASAN_SYMBOLIZER_PATH=/usr/local/bin/llvm-symbolizer
export ASAN_OPTIONS="${ASAN_OPTIONS:-detect_leaks=1:detect_stack_use_after_return=1:strict_string_checks=1:symbolize=1}"
export TR_TEST_DEADLINE_SCALE="${TR_TEST_DEADLINE_SCALE:-5}"
export LSAN_OPTIONS="${LSAN_OPTIONS:-report_objects=1:max_leaks=50}"
# the lib unit-test executable of libtransmission: the libtransmission entry that lists tests matching the filter
dir=""; exe=""
while IFS="$(printf '\t')" read -r name e; do
  [ "$name" = libtransmission ] || continue
  m=$(dirname "$(dirname "$(dirname "$(dirname "$e")")")")
  cdir=/w/crates/libtransmission
  if (cd "$cdir" && CARGO_MANIFEST_DIR="$cdir" "$e" --list 2>/dev/null | grep -q "^$filter"); then dir="$cdir"; exe="$e"; break; fi
done <"$T/asan-out/test-bins.tsv"
[ -n "$exe" ] || { echo "no test executable lists $filter" >&2; exit 2; }
targs=""; [ "$thr" = default ] || targs="--test-threads=$thr"
runs=0; fails=0; gai=0; a48=0; skp=0; i=0
tmp="$d/.cur.$$"
while [ "$i" -lt "$n" ]; do
  i=$((i+1))
  (cd "$dir" && CARGO_MANIFEST_DIR="$dir" timeout 500 "$exe" "$filter" $targs --show-output) >"$tmp" 2>&1; rc=$?
  runs=$((runs+1))
  pass=$(awk '/^test result:/ {p += $4} END {print p+0}' "$tmp")
  nf=$(grep -c '^test .* \.\.\. FAILED' "$tmp")
  a=0; grep -q '^test .*a48_ip_whitelist_matches_ipv4_mapped_peer \.\.\. FAILED' "$tmp" && a=1
  g=0; grep -q 'getaddrinfo: error' "$tmp" && g=1
  sk=0; grep -q "a48: .*skipped" "$tmp" && sk=1
  gai=$((gai+g)); a48=$((a48+a)); skp=$((skp+sk))
  if [ "$rc" -ne 0 ] || [ "$nf" -gt 0 ]; then
    fails=$((fails+1))
    k="$d/fail-$(date -u +%Y%m%dT%H%M%S)-$i.txt"
    cp "$tmp" "$k"
    echo "run $i rc=$rc pass=$pass failed_tests=$nf a48=$a getaddrinfo=$g skip=$sk kept=$k" >>"$d/runs-failed.txt"
  fi
done
rm -f "$tmp"
echo "$(date -u +%FT%TZ) label=$label filter=$filter threads=$thr runs=$runs failures=$fails a48_failures=$a48 getaddrinfo_warn_runs=$gai a48_skip_line_runs=$skp" >>"$d/summary.txt"
cat "$d/summary.txt" | tail -1
